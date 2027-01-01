#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("DEV Studio is a Windows desktop application.");
}

#[cfg(target_os = "windows")]
mod app {
    use dev3_core::BigramModel;
    use std::{ffi::OsStr, fs, os::windows::ffi::OsStrExt, path::Path, ptr};
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    };

    const ID_CORPUS: usize = 101;
    const ID_MODEL: usize = 102;
    const ID_PROMPT: usize = 103;
    const ID_TRAIN: usize = 201;
    const ID_GENERATE: usize = 202;
    const ID_INSPECT: usize = 203;

    static mut CORPUS: HWND = 0 as HWND;
    static mut MODEL: HWND = 0 as HWND;
    static mut PROMPT: HWND = 0 as HWND;
    static mut OUTPUT: HWND = 0 as HWND;
    static mut STATUS: HWND = 0 as HWND;

    fn wide(value: &str) -> Vec<u16> {
        OsStr::new(value).encode_wide().chain(Some(0)).collect()
    }

    unsafe fn control(parent: HWND, class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, id: usize) -> HWND {
        let class = wide(class);
        let text = wide(text);
        CreateWindowExW(
            0, class.as_ptr(), text.as_ptr(), WS_CHILD | WS_VISIBLE | style,
            x, y, w, h, parent, id as _, GetModuleHandleW(ptr::null()), ptr::null(),
        )
    }

    unsafe fn read_text(hwnd: HWND) -> String {
        let mut buffer = vec![0u16; 4096];
        let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
        String::from_utf16_lossy(&buffer[..len.max(0) as usize])
    }

    unsafe fn write_text(hwnd: HWND, value: &str) {
        SetWindowTextW(hwnd, wide(value).as_ptr());
    }

    unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            WM_CREATE => {
                control(hwnd, "STATIC", "DEV 3.0  /  DEV STUDIO", 0, 22, 18, 560, 28, 0);
                control(hwnd, "STATIC", "Corpus file (UTF-8 text):", 0, 22, 58, 230, 20, 0);
                CORPUS = control(hwnd, "EDIT", "rust\\examples\\sample-corpus.txt", WS_BORDER | ES_AUTOHSCROLL as u32, 22, 80, 540, 26, ID_CORPUS);
                control(hwnd, "STATIC", "Model checkpoint:", 0, 22, 118, 230, 20, 0);
                MODEL = control(hwnd, "EDIT", "dev3-model.dev3", WS_BORDER | ES_AUTOHSCROLL as u32, 22, 140, 540, 26, ID_MODEL);
                control(hwnd, "STATIC", "Prompt:", 0, 22, 178, 230, 20, 0);
                PROMPT = control(hwnd, "EDIT", "مرحبا", WS_BORDER | ES_AUTOHSCROLL as u32, 22, 200, 540, 26, ID_PROMPT);
                control(hwnd, "BUTTON", "Train model", WS_TABSTOP | BS_PUSHBUTTON as u32, 22, 246, 130, 34, ID_TRAIN);
                control(hwnd, "BUTTON", "Generate", WS_TABSTOP | BS_PUSHBUTTON as u32, 164, 246, 130, 34, ID_GENERATE);
                control(hwnd, "BUTTON", "Inspect model", WS_TABSTOP | BS_PUSHBUTTON as u32, 306, 246, 130, 34, ID_INSPECT);
                OUTPUT = control(hwnd, "EDIT", "Results will appear here.", WS_BORDER | ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32 | ES_READONLY as u32 | WS_VSCROLL, 22, 296, 540, 150, 0);
                STATUS = control(hwnd, "STATIC", "Ready. This is an experimental tiny bigram model.", 0, 22, 460, 540, 24, 0);
                0
            }
            WM_COMMAND => {
                let command = (wparam & 0xffff) as usize;
                let corpus_path = read_text(CORPUS);
                let model_path = read_text(MODEL);
                let prompt = read_text(PROMPT);
                match command {
                    ID_TRAIN => {
                        let result = (|| -> Result<String, String> {
                            let data = fs::read_to_string(&corpus_path).map_err(|e| format!("Could not read corpus: {e}"))?;
                            if data.trim().is_empty() { return Err("Corpus file is empty.".into()); }
                            let mut model = BigramModel::default();
                            model.train_text(&data);
                            model.save(Path::new(&model_path)).map_err(|e| format!("Could not save checkpoint: {e}"))?;
                            Ok(format!("Training complete.\r\nCorpus bytes: {}\r\nObserved transitions: {}\r\nSaved: {}", data.len(), model.observed_transitions(), model_path))
                        })();
                        match result {
                            Ok(message) => { write_text(OUTPUT, &message); write_text(STATUS, "Training completed."); }
                            Err(error) => { write_text(OUTPUT, &error); write_text(STATUS, "Training failed."); }
                        }
                    }
                    ID_GENERATE => {
                        match BigramModel::load(Path::new(&model_path)) {
                            Ok(model) => {
                                let generated = model.generate_sampled(&prompt, 160, 42);
                                write_text(OUTPUT, &format!("Prompt: {prompt}\r\nContinuation: {generated}"));
                                write_text(STATUS, "Generation finished (seed 42).");
                            }
                            Err(error) => { write_text(OUTPUT, &format!("Could not load checkpoint: {error}")); write_text(STATUS, "Generation failed."); }
                        }
                    }
                    ID_INSPECT => {
                        match BigramModel::load(Path::new(&model_path)) {
                            Ok(model) => {
                                let size = fs::metadata(&model_path).map(|m| m.len()).unwrap_or(0);
                                write_text(OUTPUT, &format!("Checkpoint: {model_path}\r\nSize: {size} bytes\r\nVocabulary: 259 byte/special tokens\r\nObserved transitions: {}\r\nModel type: statistical byte bigram", model.observed_transitions()));
                                write_text(STATUS, "Checkpoint loaded and inspected.");
                            }
                            Err(error) => { write_text(OUTPUT, &format!("Could not load checkpoint: {error}")); write_text(STATUS, "Inspection failed."); }
                        }
                    }
                    _ => {}
                }
                0
            }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }

    pub fn run() {
        unsafe {
            let instance = GetModuleHandleW(ptr::null());
            let class_name = wide("DEV3StudioWindow");
            let title = wide("DEV 3.0 Studio");
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: 0 as _,
                hCursor: 0 as _,
                hbrBackground: 0 as _,
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 { return; }
            let hwnd = CreateWindowExW(
                0, class_name.as_ptr(), title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT, CW_USEDEFAULT, 610, 540,
                0 as _, 0 as _, instance, ptr::null(),
            );
            if hwnd == 0 as HWND { return; }
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            let mut message = std::mem::zeroed();
            while GetMessageW(&mut message, 0 as HWND, 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn main() {
    app::run();
}
