#[link(wasm_import_module = "ito:core/net")]
unsafe extern "C" {
    pub fn fetch(ptr: i32, len: i32) -> i32;
    pub fn fetch_v2(req_ptr: i32, req_len: i32, opt_ptr: i32, opt_len: i32) -> i32;
    /// Imported only by plugins that call `Request::send_all`; wasm links an import only when
    /// something references it.
    pub fn fetch_batch(ptr: i32, len: i32) -> i32;
    /// Imported only by plugins using the final-URL-aware v3 request protocol.
    #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_net_fetch_v3")]
    pub fn fetch_v3(ptr: i32, len: i32) -> i32;
    /// Imported only by plugins using bounded v3 GET batches.
    #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_net_fetch_batch_v3")]
    pub fn fetch_batch_v3(ptr: i32, len: i32) -> i32;
    pub fn fetch_read(ptr: i32);
}

#[link(wasm_import_module = "ito:core/html")]
unsafe extern "C" {
    pub fn parse(ptr: i32, len: i32) -> i32;
    pub fn select(id: i32, ptr: i32, len: i32) -> i64;
    pub fn text(id: i32) -> i64;
    pub fn attr(id: i32, ptr: i32, len: i32) -> i64;
    // A native test binary must not bind this handle-based import to the C allocator.
    #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_html_free")]
    pub fn free(id: i32);
    pub fn html_content(id: i32) -> i64;
    pub fn outer_html(id: i32) -> i64;
    pub fn own_text(id: i32) -> i64;
}

#[link(wasm_import_module = "ito:core/std")]
unsafe extern "C" {
    #[link_name = "print"]
    pub fn sys_print(msg_ptr: i32, msg_len: i32);
}

#[link(wasm_import_module = "ito:core/defaults")]
unsafe extern "C" {
    pub fn set(key_ptr: i32, key_len: i32, val_ptr: i32, val_len: i32);
    pub fn get(key_ptr: i32, key_len: i32) -> i64;
    pub fn remove(key_ptr: i32, key_len: i32);
    pub fn set_secret(key_ptr: i32, key_len: i32, val_ptr: i32, val_len: i32);
}

#[link(wasm_import_module = "ito:core/webview")]
unsafe extern "C" {
    pub fn webview_load_url(ptr: i32, len: i32) -> i32;
    pub fn webview_execute_js(ptr: i32, len: i32) -> i32;
    pub fn webview_read_result(ptr: i32);
}

pub mod script {
    #[link(wasm_import_module = "ito:core/script")]
    unsafe extern "C" {
        /// Evaluates a JSON request synchronously and returns the encoded response length.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_script_eval_v1")]
        pub fn eval_v1(ptr: i32, len: i32) -> i32;
        /// Copies a pending response; negative results indicate absent or insufficient capacity.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_script_read_v1")]
        pub fn read_v1(dest: i32, capacity: i32) -> i32;
    }
}

pub mod protected {
    #[link(wasm_import_module = "ito:core/protected")]
    unsafe extern "C" {
        /// Runs a typed JSON protected-source operation and returns its encoded response length.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_protected_call_v1")]
        pub fn call_v1(ptr: i32, len: i32) -> i32;
        /// Copies a pending response; negative results indicate absent or insufficient capacity.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_protected_read_v1")]
        pub fn read_v1(dest: i32, capacity: i32) -> i32;
    }
}

pub mod cookies {
    #[link(wasm_import_module = "ito:core/cookies")]
    unsafe extern "C" {
        /// Queries cookie presence using the v1 JSON protocol.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_cookies_call_v1")]
        pub fn call_v1(ptr: i32, len: i32) -> i32;
        /// Copies the pending bounded response.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_cookies_read_v1")]
        pub fn read_v1(dest: i32, capacity: i32) -> i32;
    }
}

pub mod verify {
    #[link(wasm_import_module = "ito:core/verify")]
    unsafe extern "C" {
        /// Runs a verification operation using the v1 JSON protocol.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_verify_call_v1")]
        pub fn call_v1(ptr: i32, len: i32) -> i32;
        /// Copies the pending bounded response.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_verify_read_v1")]
        pub fn read_v1(dest: i32, capacity: i32) -> i32;
    }
}

/// Prints to the host's log. Off wasm (the SDK's own tests) there is no host, so nothing is printed.
pub fn print(msg: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let msg_bytes = msg.as_bytes();
        unsafe {
            sys_print(msg_bytes.as_ptr() as i32, msg_bytes.len() as i32);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = msg;
}

/// Nonblocking wall-clock host import, linked only when used.
pub mod clock {
    #[link(wasm_import_module = "ito:core/clock")]
    unsafe extern "C" {
        /// UTC Unix milliseconds; takes no guest pointers.
        #[cfg_attr(not(target_arch = "wasm32"), link_name = "ito_clock_now_v1")]
        pub fn now_v1() -> i64;
    }
}
