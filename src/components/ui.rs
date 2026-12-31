use dioxus::prelude::*;

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Outline,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonSize {
    Default,
    Sm,
    Icon,
}

#[component]
pub fn Button(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Default)] size: ButtonSize,
    #[props(default = false)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let v_class = match variant {
        ButtonVariant::Primary => "ui-btn--primary",
        ButtonVariant::Outline => "ui-btn--outline",
        ButtonVariant::Ghost => "ui-btn--ghost",
        ButtonVariant::Destructive => "ui-btn--destructive",
    };
    let s_class = match size {
        ButtonSize::Default => "",
        ButtonSize::Sm => "ui-btn--sm",
        ButtonSize::Icon => "ui-btn--icon",
    };

    rsx! {
        button {
            r#type: "button",
            class: "ui-btn {v_class} {s_class}",
            disabled,
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            {children}
        }
    }
}

#[component]
pub fn Card(children: Element) -> Element {
    rsx! {
        section { class: "ui-card", {children} }
    }
}

#[component]
pub fn CardHeader(children: Element) -> Element {
    rsx! {
        div { class: "ui-card-header", {children} }
    }
}

#[component]
pub fn CardContent(#[props(default = false)] flush: bool, children: Element) -> Element {
    let class = if flush {
        "ui-card-content ui-card-content--flush"
    } else {
        "ui-card-content"
    };
    rsx! {
        div { class, {children} }
    }
}

#[component]
pub fn Badge(children: Element) -> Element {
    rsx! {
        span { class: "ui-badge", {children} }
    }
}
