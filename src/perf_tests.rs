use std::time::Instant;

fn populated_state() -> crate::types::AppState {
    let mut state = crate::types::AppState::default();
    state.dynamic_data.global_usage.cpu = 45.0;
    state.dynamic_data.global_usage.mem_total = 16 * 1024 * 1024 * 1024;
    state.dynamic_data.global_usage.mem_used = 8 * 1024 * 1024 * 1024;
    for i in 0..60 {
        state
            .dynamic_data
            .global_usage
            .cpu_history
            .push_back(20.0 + (i % 30) as f32);
        state
            .dynamic_data
            .global_usage
            .mem_history
            .push_back(40.0 + (i % 10) as f32);
    }
    state
}

#[test]
#[ignore]
fn bench_render_frames() {
    let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
    let translator = crate::language::Translator::new(crate::language::Language::English);
    let mut state = populated_state();
    let frames = 300;
    let start = Instant::now();
    for n in 0..frames {
        state.active_tab = n % 13;
        term.draw(|f| crate::ui::render_ui(f, &mut state, false, &translator))
            .unwrap();
        term.backend_mut().clear();
    }
    let per_frame = start.elapsed() / frames as u32;
    println!("render per frame: {:?}", per_frame);
}

#[test]
fn test_buffer_cell_is_inline_copy_and_compact() {
    fn assert_copy<T: Copy>() {}
    assert_copy::<crate::term::buffer::BufferCell>();
    assert!(std::mem::size_of::<crate::term::buffer::BufferCell>() <= 24);
}

#[test]
fn test_render_frame_budget() {
    let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
    let translator = crate::language::Translator::new(crate::language::Language::English);
    let mut state = populated_state();
    let frames = 60;
    let start = Instant::now();
    for n in 0..frames {
        state.active_tab = n % 13;
        term.draw(|f| crate::ui::render_ui(f, &mut state, false, &translator))
            .unwrap();
        term.backend_mut().clear();
    }
    let avg = start.elapsed() / frames as u32;
    assert!(
        avg < std::time::Duration::from_millis(50),
        "avg frame time {:?} exceeded 50ms budget",
        avg
    );
}

#[test]
fn test_self_overhead_budget() {
    let mut monitor = crate::monitors::SystemMonitor::new();
    let oh = monitor.sample_self_overhead();
    assert!(oh.rss_bytes > 0);
    assert!(oh.rss_bytes < 512 * 1024 * 1024);
    assert!(oh.cpu_percent.is_finite());
}
