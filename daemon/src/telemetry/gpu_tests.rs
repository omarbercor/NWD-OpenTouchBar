use super::*;

#[test]
fn gpu_collector_initializes_and_reads_valid_ranges_if_present() {
    let mut collector = GpuCollector::new();
    let mut out = BTreeMap::new();
    collector.collect(&mut out);

    if let Some(&temp) = out.get("gpu_temp_c") {
        assert!((0.0..=150.0).contains(&temp), "unexpected GPU temp {temp}");
    }
    if let Some(&util) = out.get("gpu_percent") {
        assert!((0.0..=100.0).contains(&util), "unexpected GPU util {util}");
    }
    if let Some(&vram) = out.get("vram_percent") {
        assert!((0.0..=100.0).contains(&vram), "unexpected VRAM util {vram}");
    }
}
