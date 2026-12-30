//! The tray's D-Bus connection outlives a message with header parts it does not know.

use std::{io::Write as _, os::unix::net::UnixStream};

use futures::{StreamExt as _, executor::block_on, future::join};
use zbus::{Guid, Message, MessageStream, connection::Builder, message::Flags};

const TYPE: usize = 1;
const FLAGS: usize = 2;
const FIELDS: usize = 16;
const SENDER: u8 = 7;

/// A signal's bytes as they cross the bus.
fn signal(member: &str) -> Vec<u8> {
    Message::signal("/", "com.elygpui.Test", member)
        .and_then(|signal| signal.sender(":1.1"))
        .and_then(|signal| signal.with_flags(Flags::NoAutoStart))
        .and_then(|signal| signal.build(&()))
        .expect("a signal")
        .data()
        .to_vec()
}

/// The signal with its sender's field under `code`.
fn with_field(member: &str, code: u8) -> Vec<u8> {
    let mut bytes = signal(member);
    let field = (FIELDS..bytes.len())
        .step_by(8)
        .find(|&at| bytes[at..].starts_with(&[SENDER, 1, b's', 0]))
        .expect("the sender's field");
    bytes[field] = code;
    bytes
}

/// The first `count` messages a connection hands on once `sent` reaches it, up to the first error.
fn received(sent: &[Vec<u8>], count: usize) -> Vec<Message> {
    let (near, far) = UnixStream::pair().expect("a pair of sockets");
    let mut wire = far.try_clone().expect("the far end again");
    let guid = Guid::generate();
    let server = Builder::async_io_unix_stream(near)
        .server(guid)
        .expect("a server");
    let client = Builder::async_io_unix_stream(far).p2p().build();
    let (server, client) = block_on(join(server.p2p().build(), client));
    let (server, _client) = (server.expect("the near end"), client.expect("the far end"));
    let stream = MessageStream::from(&server);
    for bytes in sent {
        wire.write_all(bytes).expect("written");
    }
    block_on(
        stream
            .take(count)
            .take_while(|message| std::future::ready(message.is_ok()))
            .map(|message| message.expect("checked above"))
            .collect(),
    )
}

fn members(messages: &[Message]) -> Vec<String> {
    messages
        .iter()
        .map(|message| message.header().member().expect("a member").to_string())
        .collect()
}

#[test]
fn an_unknown_header_field_is_ignored() {
    for code in [10, 42, 255] {
        let messages = received(&[with_field("Odd", code), signal("Next")], 2);
        assert_eq!(members(&messages), ["Odd", "Next"], "field {code}");
        assert!(messages[0].header().sender().is_none(), "field {code}");
        assert!(messages[1].header().sender().is_some(), "field {code}");
    }
}

#[test]
fn an_unknown_flag_is_ignored() {
    for flag in [0x8, 0x80] {
        let mut odd = signal("Odd");
        odd[FLAGS] |= flag;
        let messages = received(&[odd, signal("Next")], 2);
        assert_eq!(members(&messages), ["Odd", "Next"], "flag {flag:#x}");
        let flags = messages[0].primary_header().flags();
        assert_eq!(flags, Flags::NoAutoStart, "flag {flag:#x}");
    }
}

#[test]
fn an_unknown_type_is_passed_over() {
    for kind in [5, 255] {
        let mut odd = signal("Odd");
        odd[TYPE] = kind;
        let messages = received(&[odd, signal("Next")], 1);
        assert_eq!(members(&messages), ["Next"], "type {kind}");
    }
}

#[test]
fn field_zero_is_still_refused() {
    assert!(received(&[with_field("Odd", 0), signal("Next")], 2).is_empty());
}
