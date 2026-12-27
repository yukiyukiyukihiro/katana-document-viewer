use super::{CloseableTabId, CloseableTabStripEvent, ConsumerApp};
pub(super) fn assert_tab_events(
    added: Vec<CloseableTabStripEvent>,
    closed: Vec<CloseableTabStripEvent>,
) {
    assert_eq!(
        vec![CloseableTabStripEvent::TabAdded {
            tab_id: CloseableTabId::new("preview")
        }],
        added
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: CloseableTabId::new("editor")
        }],
        closed
    );
}

pub(super) fn change_tab_group(app: &mut ConsumerApp) {
    let pinned = app.pin_tab("preview");
    let unpinned = app.unpin_tab("preview");
    let existing_group = app.move_tab_to_existing_group("preview", "source");
    let new_group = app.move_tab_to_new_group("preview", "review", "Review");

    assert_pin_events(pinned, unpinned);
    assert_group_events(existing_group, new_group);
}

fn assert_pin_events(pinned: Vec<CloseableTabStripEvent>, unpinned: Vec<CloseableTabStripEvent>) {
    assert_eq!(
        vec![CloseableTabStripEvent::TabPinChanged {
            tab_id: CloseableTabId::new("preview"),
            pinned: true
        }],
        pinned
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabPinChanged {
            tab_id: CloseableTabId::new("preview"),
            pinned: false
        }],
        unpinned
    );
}

fn assert_group_events(
    existing_group: Vec<CloseableTabStripEvent>,
    new_group: Vec<CloseableTabStripEvent>,
) {
    assert_eq!(
        vec![CloseableTabStripEvent::TabGroupChanged {
            tab_id: CloseableTabId::new("preview"),
            group_id: Some("source".into())
        }],
        existing_group
    );
    assert_eq!(
        vec![
            CloseableTabStripEvent::GroupCreated {
                group_id: "review".into()
            },
            CloseableTabStripEvent::TabGroupChanged {
                tab_id: CloseableTabId::new("preview"),
                group_id: Some("review".into())
            }
        ],
        new_group
    );
}
