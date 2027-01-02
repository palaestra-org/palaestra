//! What printing an input shows. The crate is built here as the server builds
//! it, so this is what a log would hold.

use protocol::input::{ClientBlock, Input};

#[test]
fn printing_inputs_shows_their_time_only() {
    // Arrange
    let input = Input {
        time: 1001,
        pitch: 0x0102,
        yaw: 0x0304,
        forward: 127,
        buttons: 1 << 31,
        ..Input::default()
    };
    let block = ClientBlock::Inputs {
        from_update: true,
        inputs: vec![input],
    };

    // Act
    let printed = format!("{block:?}");

    // Assert
    assert_eq!(
        printed,
        "Inputs { from_update: true, inputs: [Input { time: 1001, .. }] }"
    );
}
