use crownui::kit::{
    ButtonOptions, ButtonVariant, icon_button, icons, provide_configured_theme,
    sidebar_with_header, slide_transition, title_bar_spacer, window_controls,
};
use crownui::prelude::{Cx, Listeners, Styled, View, component, zstack};

use monitor_engine::EngineControl;

use super::bridge;
use super::live::LiveSnapshot;
use super::navigation::{Navigation, Page};
use super::sidebar::sidebar_menus;
use super::state::AppState;
use crate::pages;
use crate::settings::{MonitorSettings, Settings, SettingsWriter, settings_dialog};

/// The whole window. Settings, theme and the engine feed last as long as it does.
pub fn root(initial: MonitorSettings, writer: SettingsWriter, engine: EngineControl) -> impl View {
    component(move |cx| {
        provide_configured_theme(cx);
        let settings = Settings::new(cx, initial, Some(writer));
        let state = AppState::new(cx, settings, LiveSnapshot::default());
        let navigation = Navigation::new(cx, Page::Overview);
        bridge::start(cx, state, navigation, engine);
        shell(cx, state, navigation)
    })
}

/// Everything the window draws over a given state and page.
pub fn shell(cx: &mut Cx, state: AppState, navigation: Navigation) -> impl View + use<> {
    let settings_open = cx.signal(false);
    let content = slide_transition(navigation.current(), move |cx, index| {
        pages::build(cx, state, navigation, Page::from_index(index))
    })
    .flex_1();
    let header = (
        title_bar_spacer(),
        icon_button(icons::SETTINGS, "Settings")
            .variant(ButtonVariant::Ghost)
            .on_click(move |cx, _| settings_open.set(cx, true)),
        window_controls(),
    );
    zstack((
        sidebar_with_header(sidebar_menus(cx, navigation, state), header, content),
        settings_dialog(settings_open, state.settings),
    ))
}
