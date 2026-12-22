use std::rc::Rc;

use jellymc_core::library::{is_kind, is_video};
use jellymc_core::models::{BaseItem, ItemKind};

use crate::menu::{self, Item, Menu};
use crate::shell::Shell;
use crate::window::PlayRequest;
use crate::{dialogs, runtime};

pub fn make(item: &BaseItem, shell: &Rc<Shell>) -> Option<Menu> {
    if is_kind(item, ItemKind::PERSON) {
        return None;
    }
    let app = shell.app().clone();
    let mut play: Vec<Item> = Vec::new();
    if is_video(item) {
        let window = shell.window.clone();
        let target = item.clone();
        if item.resume_seconds() > 0.0 {
            play.push(menu::action("Resume", move || {
                window.play(&target, PlayRequest::default())
            }));
            let window = shell.window.clone();
            let target = item.clone();
            play.push(menu::action("Play from Beginning", move || {
                window.play(
                    &target,
                    PlayRequest {
                        from: Some(0.0),
                        ..Default::default()
                    },
                )
            }));
        } else {
            play.push(menu::action("Play", move || {
                window.play(&target, PlayRequest::default())
            }));
        }
    }
    let weak = Rc::downgrade(shell);
    let target = item.clone();
    play.push(menu::action("More Info", move || {
        if let Some(shell) = weak.upgrade() {
            shell.open(&target);
        }
    }));

    let mut mark: Vec<Item> = Vec::new();
    if !is_kind(item, ItemKind::BOX_SET) {
        let (app, target) = (app.clone(), item.clone());
        let title = if item.is_played() {
            "Mark as Unwatched"
        } else {
            "Mark as Watched"
        };
        mark.push(menu::action(title, move || {
            let (app, target) = (app.clone(), target.clone());
            runtime::fire(async move { app.set_played(&target, !target.is_played()).await });
        }));
    }
    if item.resume_seconds() > 0.0 {
        let (app, target) = (app.clone(), item.clone());
        mark.push(menu::action("Remove from Continue Watching", move || {
            let (app, target) = (app.clone(), target.clone());
            runtime::fire(async move { app.remove_from_continue_watching(&target).await });
        }));
    }

    let mut keep: Vec<Item> = Vec::new();
    if is_video(item) || is_kind(item, ItemKind::SERIES) || is_kind(item, ItemKind::SEASON) {
        let mut choices: Vec<Item> = app
            .snapshot()
            .playlists
            .into_iter()
            .map(|playlist| {
                let (app, target) = (app.clone(), item.clone());
                menu::action(&playlist.title(), move || {
                    let (app, target, playlist) = (app.clone(), target.clone(), playlist.clone());
                    runtime::fire(async move { app.add_to_playlist(&target, &playlist).await });
                })
            })
            .collect();
        let (app, target) = (app.clone(), item.clone());
        choices.push(menu::action("New Playlist\u{2026}", move || {
            let (app, target) = (app.clone(), target.clone());
            dialogs::prompt("New Playlist", "Name", "Create", move |name| {
                let (app, target) = (app.clone(), target.clone());
                runtime::fire(async move { app.new_playlist(&name, &target).await });
            });
        }));
        keep.push(menu::submenu("Add to Playlist", vec![choices]));
    }

    let mut go: Vec<Item> = Vec::new();
    if is_kind(item, ItemKind::EPISODE)
        && let Some(series_id) = item.series_id.clone()
    {
        let weak = Rc::downgrade(shell);
        let show = BaseItem {
            id: series_id.clone(),
            item_type: Some(ItemKind::new(ItemKind::SERIES)),
            name: item.series_name.clone(),
            ..Default::default()
        };
        go.push(menu::action("Go to Show", move || {
            if let Some(shell) = weak.upgrade() {
                shell.open(&show);
            }
        }));
        if let Some(season_id) = item.season_id.clone() {
            let weak = Rc::downgrade(shell);
            let season = BaseItem {
                id: season_id,
                item_type: Some(ItemKind::new(ItemKind::SEASON)),
                name: item.season_name.clone(),
                series_id: Some(series_id),
                series_name: item.series_name.clone(),
                ..Default::default()
            };
            go.push(menu::action("Go to Season", move || {
                if let Some(shell) = weak.upgrade() {
                    shell.open(&season);
                }
            }));
        }
    }
    Some(Menu::new(vec![play, mark, keep, go]))
}

pub fn menu_for(shell: &Rc<Shell>) -> crate::cards::MenuFor {
    let weak = Rc::downgrade(shell);
    Rc::new(move |item| weak.upgrade().and_then(|shell| make(item, &shell)))
}

pub fn opener(shell: &Rc<Shell>) -> crate::cards::Activate {
    let weak = Rc::downgrade(shell);
    Rc::new(move |item| {
        if let Some(shell) = weak.upgrade() {
            shell.open(item);
        }
    })
}
