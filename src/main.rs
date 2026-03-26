use adw::prelude::{
    BoxExt as _, ButtonExt as _, GtkWindowExt as _, NavigationPageExt as _, OrientableExt as _,
    SidebarItemExt as _,
};
use gtk::{gio::prelude::ListModelExtManual as _, prelude::WidgetExt as _};

#[derive(Debug)]
enum AppMsg {
    ChooseFile,
}

#[derive(Debug)]
struct AppModel {
    counter: u8,
}

#[relm4::component(async)]
impl relm4::component::SimpleAsyncComponent for AppModel {
    type Init = u8;
    type Input = AppMsg;
    type Output = ();

    view! {
        adw::ApplicationWindow {
            set_title: Some("Replica"),
            set_default_width: 300,
            set_default_height: 100,

            adw::NavigationSplitView {
                set_min_sidebar_width: 220.0,

                #[wrap(Some)]
                set_sidebar = &adw::NavigationPage {
                    set_title: "Replica",

                    adw::ToolbarView {
                        add_top_bar = &adw::HeaderBar {
                            pack_start = &gtk::Button {
                                set_icon_name: "list-add-symbolic",
                            },

                            pack_end = &gtk::MenuButton {
                                set_tooltip_text: Some("Preferences"),
                                // set_menu_model: Some("primary_menu"),
                                set_icon_name: "open-menu-symbolic",
                                set_primary: true,
                            },
                        },

                        adw::Sidebar {
                            append = adw::SidebarSection {
                                append = adw::SidebarItem {
                                    set_title: Some("All transfers"),
                                    set_icon_name: Some("view-list-bullet-symbolic"),
                                }
                            },
                            append = adw::SidebarSection {
                                set_title: Some("Transfers"),
                                append = adw::SidebarItem {
                                    set_title: Some("Transfer 1"),
                                    set_icon_name: Some("folder-documents-symbolic"),
                                }
                            },
                        }
                    },
                },

                adw::NavigationPage {
                    set_title: "Replica",

                    adw::ToolbarView {
                        add_top_bar = &adw::HeaderBar {
                            set_show_title: false
                        },

                        adw::StatusPage {
                            set_icon_name: Some("network-transmit"),
                            set_title: "Replica",
                            set_description: Some("Drag or select a file or directory"),

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_spacing: 18,
                                set_halign: gtk::Align::Center,

                                gtk::Button::with_label("Select a file or directory") {
                                    add_css_class: "pill",
                                    connect_clicked => AppMsg::ChooseFile,
                                },
                            },
                        },
                    },
                },
            },
        }
    }

    async fn init(
        counter: Self::Init,
        root: Self::Root,
        sender: relm4::AsyncComponentSender<Self>,
    ) -> relm4::component::AsyncComponentParts<Self> {
        let model = AppModel { counter };
        let widgets = view_output!();

        relm4::component::AsyncComponentParts { model, widgets }
    }

    async fn update(&mut self, msg: Self::Input, _sender: relm4::AsyncComponentSender<Self>) {
        match msg {
            AppMsg::ChooseFile => {
                let selected_files = gtk::FileDialog::new()
                    .select_multiple_folders_future(None::<&gtk::Window>)
                    .await;

                let _ = match selected_files {
                    Ok(files) => files,
                    Err(_) => return,
                };
            }
        }
    }
}

fn main() {
    let app = relm4::RelmApp::new("work.neets.Replica");
    app.run_async::<AppModel>(0);
}
