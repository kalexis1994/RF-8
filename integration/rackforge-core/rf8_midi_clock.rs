//! Replay native MIDI Clock through a Rack and compare it to the JP-8's divided
//! gate at the same sample offsets. Set RF8_CLOCK_PACKAGE to an unpacked RF-8
//! 0.21.0 or later and run this test with --ignored.
#![cfg(not(target_arch = "wasm32"))]

use rackforge_core::parallel_render::{RenderPool, RenderTelemetry};
use rackforge_core::parameter_link::ControlLayers;
use rackforge_core::rack_voice::{
    RackEngine, RackMidiStageRuntimeSpec, RackSlotRuntimeSpec, RackSlotStateLoad,
};
use rackforge_core::{LoadedPlugin, PluginPackage};
use rackforge_midi_api::{
    CompiledMidiRoute, IngressMidiEvent, MIDI_ROUTING_SCHEMA_VERSION, MidiInputBusId, MidiPacket,
    MidiRoute, MidiRouteId, MidiRouteMatch, MidiRouteTarget, MidiSourceDescriptor, MidiSourceId,
    MidiSourceKey, MidiSourceRegistry, MidiTargetId, PluginChannelModel,
};
use rackforge_performance_api::RackMidiTransform;
use std::collections::BTreeMap;
use std::path::PathBuf;

const BLOCK: u32 = 128;
const SOURCE: MidiSourceKey = MidiSourceKey::new(7);

fn render(
    loaded: &LoadedPlugin,
    state: Vec<u8>,
    route: &CompiledMidiRoute,
    trace: &[(u32, &[u8])],
) -> Vec<f32> {
    let id = loaded.descriptor().id.clone();
    let plugins = BTreeMap::from([(id.clone(), loaded)]);
    let slot = RackSlotRuntimeSpec {
        slot_id: "rack.clock/rf8".into(),
        plugin_id: id,
        state: RackSlotStateLoad::Opaque(state),
        midi_stages: vec![RackMidiStageRuntimeSpec {
            transform: RackMidiTransform {
                source_channels: vec![1],
                target_channel: Some(4),
                ..Default::default()
            },
            keyboard_parts: None,
        }],
        audio_sources: Vec::new(),
        sends_to_main: true,
        level_per_mille: 1000,
        pan_per_mille: 0,
    };
    let mut rack = RackEngine::build(&plugins, &[slot], 48_000, BLOCK, 2).unwrap();
    let mut layers = ControlLayers::default();
    let telemetry = RenderTelemetry::new(1);
    let mut pool = RenderPool::with_workers(0, telemetry.clone());
    let mut trace = trace.iter().copied().peekable();
    let mut output = Vec::new();
    let mut block = [0.0; BLOCK as usize * 2];
    for start in (0..32_768).step_by(BLOCK as usize) {
        while let Some((frame, message)) = trace.next_if(|(frame, _)| *frame < start + BLOCK) {
            let offset = frame - start;
            let packet = MidiPacket::new(offset, message)
                .ok()
                .or_else(|| MidiPacket::clock_realtime(offset, message))
                .unwrap();
            rack.route(
                IngressMidiEvent {
                    source: SOURCE,
                    packet,
                },
                Some(route),
                &mut layers,
            );
        }
        rack.render(&mut pool, &telemetry, BLOCK, 2_666_667, None, &mut block)
            .unwrap();
        output.extend_from_slice(&block);
    }
    assert!(trace.next().is_none());
    output
}

#[test]
#[ignore = "requires RF8_CLOCK_PACKAGE pointing to the packaged RF-8"]
fn rf8_din_clock_matches_divided_gates_through_the_host() {
    let root = PathBuf::from(std::env::var_os("RF8_CLOCK_PACKAGE").expect("RF8_CLOCK_PACKAGE"));
    let package = PluginPackage::open(&root).unwrap();
    // SAFETY: this test loads the packaged RF-8 wasm-v1 component in the sandbox.
    let loaded = unsafe { LoadedPlugin::load(&package, None, &BTreeMap::new(), None) }.unwrap();
    let mut instance = loaded.create_instance().unwrap();
    instance.activate(48_000.0, BLOCK, 0, 2).unwrap();
    instance.load_preset("jp-36").unwrap();
    let arpeggiator = loaded
        .parameters()
        .parameters
        .iter()
        .find(|p| p.id == "arpeggiator-enabled")
        .unwrap();
    instance.set_parameter(arpeggiator.index, 1.0).unwrap();
    let din = instance.save_state().unwrap();
    let clock = loaded
        .parameters()
        .parameters
        .iter()
        .find(|p| p.id == "arp-clock")
        .unwrap();
    instance.set_parameter(clock.index, 1.0).unwrap();
    let external = instance.save_state().unwrap();

    let mut sources = MidiSourceRegistry::default();
    sources
        .register(
            SOURCE,
            MidiSourceDescriptor {
                id: MidiSourceId::new("controller.clock").unwrap(),
                name: "Clock test".into(),
                primary: true,
            },
        )
        .unwrap();
    let route = MidiRoute {
        schema_version: MIDI_ROUTING_SCHEMA_VERSION,
        id: MidiRouteId::new("play.clock").unwrap(),
        enabled: true,
        matches: MidiRouteMatch::default(),
        transform: Default::default(),
        target: MidiRouteTarget {
            instance_id: MidiTargetId::new("rack.clock").unwrap(),
            input_bus_id: MidiInputBusId::new("main").unwrap(),
        },
    }
    .compile(&sources, PluginChannelModel::SinglePart)
    .unwrap();

    let notes: [(u32, &[u8]); 2] = [(13, &[0x90, 60, 100]), (31, &[0x90, 67, 100])];
    let mut native = notes.to_vec();
    native.push((61, &[0xfa]));
    native.extend((0..25).map(|tick| (173 + 1000 * tick, &[0xf8][..])));
    native.push((24_661, &[0xfc]));
    let mut divided = notes.to_vec();
    for (frame, value) in [
        (173, 127),
        (6173, 0),
        (12_173, 127),
        (18_173, 0),
        (24_173, 127),
        (24_661, 0),
    ] {
        divided.push((
            frame,
            if value == 127 {
                &[0xb0, 119, 127]
            } else {
                &[0xb0, 119, 0]
            },
        ));
    }
    let actual = render(&loaded, din, &route, &native);
    let expected = render(&loaded, external, &route, &divided);
    assert!(actual[..173 * 2].iter().all(|sample| *sample == 0.0));
    assert!(actual.iter().any(|sample| sample.abs() > 0.01));
    for (sample, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
        assert_eq!(actual.to_bits(), expected.to_bits(), "sample {sample}");
    }
}
