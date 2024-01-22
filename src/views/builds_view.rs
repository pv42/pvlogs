use std::cmp::Ordering;

use yew::prelude::*;
use yew_router::prelude::Link;

use crate::builds::{BuildGuesser, PlayerBuildData};
use crate::components::table_v2::TableV2;
use crate::components::table_v2::{TableColAlignment, TableHeaderEntry};
use crate::yew_main::Route;

#[function_component(BuildsView)]
pub fn builds_view() -> Html {
    html! {
        <div class="overflow-auto">
        <div class="container mt-2">
        <TableV2<PlayerBuildData> table_id="builds" data={BuildGuesser::new().get_builds()} columns={vec![
            Box::new(TableHeaderEntry::<PlayerBuildData> {
                name: "Name".to_string(),
                content: Box::new(|row| html! { <Link<Route> to={Route::Build {build_hash: row.hash}}> {row.name.clone()} </Link<Route>> }),
                cmp_fn: Box::new(|a, b| a.name.cmp(&b.name)),
                is_sortable: true,
                alignment: TableColAlignment::AlignStart,
                ..Default::default()
            }),
            Box::new(TableHeaderEntry {
                name: "Profession".to_string(),
                content: Box::new(|row| html! {
                    <>
                        <img src={format!("/img/{}_tango_icon_20px.png", &row.profession)} alt={row.profession.clone()} class="small-icon"/>
                        {row.profession.clone()}
                    </>}),
                cmp_fn: Box::new(|a, b| a.profession.cmp(&b.profession)),
                is_sortable: true,
                alignment: TableColAlignment::AlignStart,
                ..Default::default()
            }),
            Box::new(TableHeaderEntry {
                name: "Boons".to_string(),
                content: Box::new(|row| html! {
                    <>
                        if row.alac { <img class={"small-icon"} src={"/img/30328_alacrity.png"}/> }
                        if row.quick { <img class={"small-icon"} src={"/img/1187_quickness.png"}/> }
                    </>}),
                cmp_fn: Box::new(|a, b| a.alac.cmp(&b.alac).then(a.quick.cmp(&b.quick))),
                is_sortable: true,
                alignment: TableColAlignment::AlignStart,
                ..Default::default()
            }),
            Box::new(TableHeaderEntry {
                name: "Healer".to_string(),
                content: Box::new(|row| html! {
                    <>
                        if row.heal {{"Yes"}} else {{"No"}}
                    </>}),
                cmp_fn:  Box::new(|a, b| a.heal.cmp(&b.heal)),
                is_sortable: true,
                alignment: TableColAlignment::AlignStart,
                ..Default::default()
            }),
            Box::new(TableHeaderEntry {
                name: "Damage Type".to_string(),
                content: Box::new(|row| html! {row.damage_type.to_string()}),
                cmp_fn:  Box::new(|a, b| a.damage_type.partial_cmp(&b.damage_type).unwrap_or(Ordering::Equal)),
                is_sortable: true,
                alignment: TableColAlignment::AlignStart,
                ..Default::default()
            })
        ]
        } />
        </div>
        </div>
    }
}
