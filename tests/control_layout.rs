use rackforge_midi_api::{
    ParameterLinkMessage, ParameterLinkMode,
    control_layout::{ControlLayout, SlottedInput, derive_controller_map},
    controller_map::MappedInput,
};
use rackforge_plugin_api::{ParameterKind, ParameterSchema};

fn layout() -> ControlLayout {
    let layout: ControlLayout =
        serde_json::from_str(include_str!("../package/metadata/control-layout.json")).unwrap();
    layout.validate().unwrap();
    assert_eq!(layout.plugin_id, "org.rackforge.rf-8");
    layout
}

#[test]
fn every_slot_targets_a_writable_control_in_its_native_domain() {
    let schema: ParameterSchema =
        serde_json::from_str(include_str!("../package/metadata/parameters.json")).unwrap();
    schema.validate().unwrap();
    let layout = layout();
    assert_eq!(layout.slots.len(), 52);
    for binding in &layout.slots {
        let target = schema
            .parameters
            .iter()
            .find(|p| p.id == binding.parameter_id)
            .unwrap();
        assert!(!target.flags.read_only);
        match (&binding.mode, &target.kind) {
            (ParameterLinkMode::Trigger, ParameterKind::Trigger) => {
                assert_eq!(target.id, "computune")
            }
            (
                ParameterLinkMode::Direct,
                ParameterKind::Float { .. } | ParameterKind::Integer { .. },
            )
            | (ParameterLinkMode::Step { .. }, ParameterKind::Integer { .. }) => (),
            (ParameterLinkMode::Toggle { .. }, ParameterKind::Boolean { .. }) => {
                assert_eq!(binding.mode.values(), [1., 0.])
            }
            (
                ParameterLinkMode::Toggle { .. } | ParameterLinkMode::Cycle { .. },
                ParameterKind::Enum { choices, .. },
            ) => {
                let mut values = binding.mode.values();
                values.sort_by(f64::total_cmp);
                assert_eq!(
                    values,
                    choices
                        .iter()
                        .map(|choice| f64::from(choice.value))
                        .collect::<Vec<_>>()
                );
            }
            _ => panic!("Unsupported mapping for {}", target.id),
        }
    }
    for link in schema.semantic_controls {
        let parameter = &schema.parameters[link.parameter_index as usize];
        assert!(
            parameter.id == "output-level"
                || layout
                    .slots
                    .iter()
                    .any(|s| s.parameter_id == parameter.id && s.slot.is_continuous())
        );
    }
}

#[test]
fn controllers_with_one_or_three_rows_receive_distinct_valid_links() {
    let layout = layout();
    for count in [8, 16, 52] {
        let controls: Vec<_> = layout
            .slots
            .iter()
            .take(count)
            .enumerate()
            .map(|(index, slot)| SlottedInput {
                slot: slot.slot,
                input: MappedInput {
                    id: format!("input-{index}"),
                    name: format!("Input {index}"),
                    channel: Default::default(),
                    relative: None,
                    message: ParameterLinkMessage::ControlChange {
                        controller: 20 + index as u8,
                    },
                },
            })
            .collect();
        let map = derive_controller_map(
            "test.keyboard",
            "Keyboard",
            &controls,
            None,
            std::slice::from_ref(&layout),
        );
        map.validate().unwrap();
        let links = &map.plugins[0].mappings;
        let base = links.iter().filter(|link| link.layer.is_base());
        assert_eq!(base.clone().count(), count);
        if count == 8 {
            let alternate = links
                .iter()
                .filter(|link| !link.layer.is_base())
                .map(|m| &m.parameter_id);
            assert!(alternate.eq(layout.slots[8..16].iter().map(|slot| &slot.parameter_id)));
        }
        for (mapped, slot) in base.zip(&layout.slots) {
            assert_eq!(mapped.parameter_id, slot.parameter_id);
            assert_eq!(mapped.mode, slot.mode);
        }
    }
}
