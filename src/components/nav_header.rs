use crate::yew_main::Route;
use gloo_console::log;
use std::collections::HashMap;
use yew::prelude::*;
use yew_router::components::Link;

use yew_bootstrap::component::NavBar;
use yew_router::hooks::use_location;
use yew_router::Routable;

#[derive(Properties, PartialEq)]
struct NavRouterItemProps {
    to: Route,
    text: String,
}

#[function_component(NavRouterItem)]
fn nav_router_item(NavRouterItemProps { to, text }: &NavRouterItemProps) -> Html {
    let current = Route::from_path(use_location().unwrap().path(), &HashMap::new());
    let mut classes = vec!["nav-link"];
    if current.as_ref() == Some(to) {
        classes.push("active");
    }
    html! {
        <li class="nav-item">
            <Link<Route> classes={classes!(classes)} to={to.clone()}>{{text}}</Link<Route>>
        </li>
    }
}

#[function_component(NavHeader)]
pub fn nav_header() -> Html {
    html!(
        <NavBar nav_id={"main-nav"} class="navbar-expand-lg navbar-dark bg-primary" expanded={true}>
            <NavRouterItem text="Bosses" to={Route::Home} />
            <NavRouterItem text="Builds" to={Route::Builds}/>
            <NavRouterItem text="Timeline" to={Route::Timeline}/>
            <NavRouterItem text="Import Logs" to={Route::Import}/>
        </NavBar>
    )
}
