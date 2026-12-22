use std::sync::atomic::{AtomicBool, Ordering};

use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};

use super::*;
use crate::client::DeviceIdentity;
use crate::test_server::eventually;

fn decode(text: &str) -> Option<ServerMessage> {
    ServerMessage::decode(text)
}

#[test]
fn reads_what_jellyfin_sends() {
    assert_eq!(
        decode(r#"{"MessageId":"416cf1d220a948ff955a851ffe38b4fb","Data":60,"MessageType":"ForceKeepAlive"}"#),
        Some(ServerMessage::ForceKeepAlive { seconds: 60 })
    );
    let changed = decode(
        r#"{"MessageId":"c85e","Data":{"UserId":"8cbc","UserDataList":[{"PlaybackPositionTicks":0,"PlayCount":0,"IsFavorite":false,"Played":true,"Key":"10378","ItemId":"4216"},{"PlayedPercentage":50,"UnplayedItemCount":2,"PlaybackPositionTicks":0,"PlayCount":0,"IsFavorite":false,"Played":false,"Key":"x","ItemId":"series"}]},"MessageType":"UserDataChanged"}"#,
    );
    let change = |id: &str, played: bool| UserDataChange {
        item_id: id.into(),
        playback_position_ticks: Some(0),
        played: Some(played),
        is_favorite: Some(false),
    };
    assert_eq!(
        changed,
        Some(ServerMessage::UserDataChanged(vec![
            change("4216", true),
            change("series", false)
        ]))
    );
}

#[test]
fn reads_remote_control() {
    let Some(ServerMessage::Play(request)) = decode(
        r#"{"MessageType":"Play","Data":{"ItemIds":["a","b"],"StartPositionTicks":600000000,"PlayCommand":"PlayNow","StartIndex":1,"AudioStreamIndex":2}}"#,
    ) else {
        panic!("not a play message");
    };
    assert_eq!(request.item_id().as_deref(), Some("b"));
    assert_eq!(request.start(), Some(60.0));
    assert_eq!(request.audio_stream_index, Some(2));
    assert_eq!(
        decode(r#"{"MessageType":"Playstate","Data":{"Command":"Seek","SeekPositionTicks":300000000}}"#),
        Some(ServerMessage::Playstate(RemotePlaystate {
            command: "Seek".into(),
            seek_position_ticks: Some(300_000_000),
        }))
    );
    let Some(ServerMessage::Command(command)) = decode(
        r#"{"MessageType":"GeneralCommand","Data":{"Name":"DisplayMessage","Arguments":{"Header":"Hi","Text":"From the phone","TimeoutMs":"5000"}}}"#,
    ) else {
        panic!("not a command");
    };
    assert_eq!(command.name, "DisplayMessage");
    assert_eq!(command.argument("Header").as_deref(), Some("Hi"));
    assert_eq!(command.argument("text").as_deref(), Some("From the phone"));
    assert_eq!(
        decode(r#"{"MessageType":"LibraryChanged","Data":{"ItemsAdded":["x"]}}"#),
        Some(ServerMessage::LibraryChanged)
    );
    assert_eq!(
        decode(r#"{"MessageType":"ScheduledTaskEnded","Data":{}}"#),
        Some(ServerMessage::Other("ScheduledTaskEnded".into()))
    );
    assert_eq!(decode("not json"), None);
}

#[test]
fn a_start_index_past_the_end_plays_the_last() {
    let request = RemotePlay {
        item_ids: Some(vec!["a".into(), "b".into()]),
        start_index: Some(7),
        ..Default::default()
    };
    assert_eq!(request.item_id().as_deref(), Some("b"));
    assert_eq!(RemotePlay::default().item_id(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_socket_signs_in_with_the_header_and_answers_keep_alive() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(None::<(String, String)>));
    let keep_alive = Arc::new(AtomicBool::new(false));
    let (seen_by_server, kept) = (seen.clone(), keep_alive.clone());
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut socket = tokio_tungstenite::accept_hdr_async(stream, |request: &Request, response: Response| {
            let authorization = request
                .headers()
                .get("Authorization")
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_string();
            *seen_by_server.lock().unwrap() = Some((request.uri().to_string(), authorization));
            Ok(response)
        })
        .await
        .unwrap();
        socket
            .send(Message::text(r#"{"MessageType":"ForceKeepAlive","Data":10}"#))
            .await
            .unwrap();
        socket
            .send(Message::text(r#"{"MessageType":"LibraryChanged","Data":{}}"#))
            .await
            .unwrap();
        while let Some(Ok(message)) = socket.next().await {
            if message.to_text().unwrap_or_default().contains("KeepAlive") {
                kept.store(true, Ordering::SeqCst);
                break;
            }
        }
        let _ = socket.close(None).await;
    });
    let diagnostics = Arc::new(Diagnostics::new());
    let realtime = Realtime::new(Handle::current(), diagnostics.clone());
    let heard = Arc::new(Mutex::new(Vec::new()));
    let log = heard.clone();
    realtime.on_message(move |message| log.lock().unwrap().push(message));
    let client =
        JellyfinClient::new(address, DeviceIdentity::new("Test", "device-1", "0.1.0")).signed_in("secret-token", "u");
    realtime.connect(client);
    eventually(|| heard.lock().unwrap().len() == 2).await;
    assert!(realtime.is_connected());
    assert_eq!(heard.lock().unwrap()[1], ServerMessage::LibraryChanged);
    let (uri, authorization) = seen.lock().unwrap().clone().unwrap();
    assert_eq!(uri, "/socket?deviceId=device-1");
    assert!(authorization.contains(r#"Token="secret-token""#));
    tokio::time::sleep(Duration::from_millis(5500)).await;
    assert!(keep_alive.load(Ordering::SeqCst));
    eventually(|| diagnostics.text().contains("again in 5 s")).await;
    assert!(diagnostics.text().contains("socket open"));
    assert!(!realtime.is_connected());
    realtime.disconnect();
}
