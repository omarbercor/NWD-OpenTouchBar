use super::*;

fn sample_outputs() -> Vec<AudioOutputDevice> {
    vec![
        AudioOutputDevice {
            id: "dev-speakers".to_string(),
            name: "Speakers (USB Audio DAC)".to_string(),
            is_default: true,
        },
        AudioOutputDevice {
            id: "dev-monitor".to_string(),
            name: "HDMI Monitor Audio".to_string(),
            is_default: false,
        },
        AudioOutputDevice {
            id: "dev-headphones".to_string(),
            name: "Headphones (Sony WH-1000XM4)".to_string(),
            is_default: false,
        },
    ]
}

#[test]
fn cycles_all_outputs_when_filter_empty() {
    let outputs = sample_outputs();
    let next = resolve_next_output(&outputs, &[]).expect("next");
    assert_eq!(next.id, "dev-monitor");
}

#[test]
fn cycles_user_subset_by_case_insensitive_substring() {
    let outputs = sample_outputs();
    let filter = vec!["usb".to_string(), "headphones".to_string()];
    let next = resolve_next_output(&outputs, &filter).expect("next");
    assert_eq!(next.id, "dev-headphones");

    let mut flipped = sample_outputs();
    flipped[0].is_default = false;
    flipped[2].is_default = true;
    let wrapped = resolve_next_output(&flipped, &filter).expect("wrapped");
    assert_eq!(wrapped.id, "dev-speakers");
}

#[test]
fn switches_to_first_subset_entry_when_default_outside_subset() {
    let mut outputs = sample_outputs();
    outputs[0].is_default = false;
    outputs[1].is_default = true;
    let filter = vec!["USB".to_string(), "Headphones".to_string()];
    let next = resolve_next_output(&outputs, &filter).expect("first in filter");
    assert_eq!(next.id, "dev-speakers");
}

#[test]
fn resolves_target_by_id_or_name_substring() {
    let outputs = sample_outputs();
    assert_eq!(resolve_target_output(&outputs, "dev-monitor").map(|d| d.id.as_str()), Some("dev-monitor"));
    assert_eq!(resolve_target_output(&outputs, "sony").map(|d| d.id.as_str()), Some("dev-headphones"));
    assert!(resolve_target_output(&outputs, "nonexistent").is_none());
}
