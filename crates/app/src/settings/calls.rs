use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use super::rows::{Choice, caption, control_row, select, text_button, toggle_row};
use crate::app_state::AppState;
use crate::call::{AudioChoice, JoinOptions};
use crate::i18n::tr;
use crate::notify::NotificationCenter;
use crate::notify::sounds::{Ringtone, RingtoneCallType};
use crate::theme;

pub fn render(app: &Entity<AppState>, center: &Entity<NotificationCenter>, cx: &App) -> Div {
    let ringtones = center.read(cx).settings().sounds.ringtones;
    let rows = RingtoneCallType::ALL
        .into_iter()
        .filter(|call_type| {
            *call_type == RingtoneCallType::Regular || ringtones.get(*call_type) != Ringtone::Ring
        })
        .map(|call_type| ringtone_row(center, call_type, ringtones.get(call_type)));
    v_flex()
        .w_full()
        .children(join_default_rows(app, cx))
        .child(caption(tr("settings.calls.ringtones_caption")))
        .children(rows)
}

fn join_default_rows(app: &Entity<AppState>, cx: &App) -> Vec<AnyElement> {
    let options = app.read(cx).join_options.clone();
    let audio_app = app.clone();
    let audio = options.audio;
    let audio_choices = [AudioChoice::Computer, AudioChoice::NoAudio]
        .into_iter()
        .map(|choice| {
            let app = audio_app.clone();
            Choice::new(audio_label(choice), choice == audio, move |cx| {
                app.update(cx, |app, cx| {
                    let mut options = app.join_options.clone();
                    options.audio = choice;
                    app.set_join_options(options, cx);
                });
            })
        })
        .collect();
    vec![
        caption(tr("settings.calls.join_defaults")).into_any_element(),
        toggle_row(
            "settings-calls-start-muted",
            tr("settings.calls.start_muted"),
            tr("settings.calls.start_muted_detail"),
            theme::text_muted(),
            !options.mic_on,
        )
        .on_click(toggle_click(app.clone(), |options| {
            options.mic_on = !options.mic_on
        }))
        .into_any_element(),
        toggle_row(
            "settings-calls-start-camera-off",
            tr("settings.calls.start_camera_off"),
            tr("settings.calls.start_camera_off_detail"),
            theme::text_muted(),
            !options.camera_on,
        )
        .on_click(toggle_click(app.clone(), |options| {
            options.camera_on = !options.camera_on
        }))
        .into_any_element(),
        control_row(
            tr("settings.calls.join_audio"),
            tr("settings.calls.join_audio_detail"),
            select(
                "settings-calls-join-audio",
                audio_label(audio),
                false,
                audio_choices,
            ),
        )
        .into_any_element(),
    ]
}

fn toggle_click(
    app: Entity<AppState>,
    change: fn(&mut JoinOptions),
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx: &mut App| {
        app.update(cx, |app, cx| {
            let mut options = app.join_options.clone();
            change(&mut options);
            app.set_join_options(options, cx);
        });
    }
}

fn audio_label(choice: AudioChoice) -> SharedString {
    match choice {
        AudioChoice::Computer => tr("settings.calls.audio_computer").into(),
        AudioChoice::NoAudio => tr("settings.calls.audio_none").into(),
    }
}

fn ringtone_row(
    center: &Entity<NotificationCenter>,
    call_type: RingtoneCallType,
    current: Ringtone,
) -> Div {
    let choices = Ringtone::ALL
        .iter()
        .map(|ringtone| {
            let (center, ringtone) = (center.clone(), *ringtone);
            Choice::new(ringtone.label(), ringtone == current, move |cx| {
                center.update(cx, |center, cx| {
                    center.update_settings(cx, |settings| {
                        settings.sounds.ringtones.set(call_type, ringtone)
                    });
                    center.preview_sound(ringtone.file_name(), cx);
                })
            })
        })
        .collect();
    let (id, preview_id) = ringtone_ids(call_type);
    let preview_center = center.clone();
    control_row(
        call_type.label(),
        "",
        h_flex()
            .gap(px(8.))
            .items_center()
            .child(select(id, current.label(), false, choices))
            .child(
                text_button(preview_id, "Preview").on_click(move |_, _, cx| {
                    preview_center.update(cx, |center, cx| {
                        center.preview_sound(current.file_name(), cx)
                    })
                }),
            ),
    )
}

fn ringtone_ids(call_type: RingtoneCallType) -> (&'static str, &'static str) {
    match call_type {
        RingtoneCallType::Regular => ("ringtone-regular", "ringtone-regular-preview"),
        RingtoneCallType::CallGroup => ("ringtone-call-group", "ringtone-call-group-preview"),
        RingtoneCallType::CallQueue => ("ringtone-call-queue", "ringtone-call-queue-preview"),
        RingtoneCallType::Delegate => ("ringtone-delegate", "ringtone-delegate-preview"),
    }
}
