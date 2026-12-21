#![allow(clippy::empty_docs)] // Clippy bug
use js_sys::{Array, Object, Uint32Array};
use pob::TreeSpec;
use shared::GameVersion;
use sycamore::prelude::{GenericNode, NodeRef};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::HtmlElement;

use crate::utils::{from_ref, reflect_set};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen]
    type TreeObj;

    #[wasm_bindgen(method, js_name=tree_load)]
    fn load(this: &TreeObj, data: JsValue);

    #[wasm_bindgen(method, js_name=tree_highlight)]
    fn highlight(this: &TreeObj, data: JsValue);
}

pub struct SvgTree(TreeObj);

impl SvgTree {
    pub fn url(gv: GameVersion, spec: &TreeSpec) -> &'static str {
        use GameVersion::*;
        match (gv, spec.version) {
            (One, Some("3_15") | Some("3.15")) => "/assets/3.15.svg",
            (One, Some("3_16") | Some("3.16")) => "/assets/3.16.svg",
            (One, Some("3_17") | Some("3.17")) => "/assets/3.17.svg",
            (One, Some("3_18") | Some("3.18")) => "/assets/3.18.svg",
            (One, Some("3_19") | Some("3.19")) => "/assets/3.19.svg",
            (One, Some("3_20") | Some("3.20")) => "/assets/3.20.svg",
            (One, Some("3_21") | Some("3.21")) => "/assets/3.21.svg",
            (One, Some("3_22") | Some("3.22")) => "/assets/3.22.svg",
            (One, Some("3_23") | Some("3.23")) => "/assets/3.23.svg",
            (One, Some("3_24") | Some("3.24")) => "/assets/3.24.svg",
            (One, Some("3_25") | Some("3.25")) => "/assets/3.25.svg",
            (One, Some("3_26") | Some("3.26")) => "/assets/3.26.svg",
            (One, Some("3_27") | Some("3.27")) => "/assets/3.27.svg",
            (One, Some("3_28") | Some("3.28")) => "/assets/3.28.svg",
            (One, _) => "/assets/3.29.svg",
            (Two, Some("0_1") | Some("0.1")) => "/assets/4.0.svg",
            (Two, Some("0_2") | Some("0.2")) => "/assets/4.0.svg",
            (Two, Some("0_3") | Some("0.3")) => "/assets/4.0.svg",
            (Two, Some("0_4") | Some("0.4")) => "/assets/4.4.svg",
            (Two, Some("0_5") | Some("0.5")) => "/assets/4.5.svg",
            (Two, Some("1_0") | Some("1.0")) => "/assets/1.0.svg",
            (Two, _) => "/assets/1.0.svg",
        }
    }

    pub fn from_ref<G: GenericNode>(node_ref: &NodeRef<G>) -> Option<Self> {
        let inner = from_ref::<web_sys::HtmlObjectElement>(node_ref)
            .content_window()?
            .unchecked_into::<TreeObj>();

        Some(Self(inner))
    }

    pub fn element(&self) -> HtmlElement {
        self.0.clone().unchecked_into()
    }

    pub fn load(&self, spec: &TreeSpec<'_>) {
        let obj = Object::new();
        reflect_set(&obj, "nodes", Uint32Array::from(spec.nodes));
        reflect_set(&obj, "classId", spec.class_id);
        reflect_set(&obj, "ascendancyId", spec.ascendancy_id);
        reflect_set(&obj, "alternateAscendancyId", spec.alternate_ascendancy_id);

        self.0.load(obj.into());
    }

    pub fn highlight<I, T>(&self, nodes: I)
    where
        I: Iterator<Item = T>,
        T: Into<JsValue>,
    {
        let obj = Array::new();
        for node_id in nodes {
            obj.push(&node_id.into());
        }

        self.0.highlight(obj.into());
    }

    pub fn clear_highlight(&self) {
        self.0.highlight(Array::new().into());
    }
}
