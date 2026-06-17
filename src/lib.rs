// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#[macro_export]
macro_rules! error {
    () => {
        println!("[{}] [\x1b[91mERROR\x1b[0m]", time::Date::now(9));
    };
    ($($arg:tt)*) => {{
        println!("[{}] [\x1b[91mERROR\x1b[0m] {}", time::Date::now(9), format!($($arg)*));
    }};
}

#[macro_export]
macro_rules! info {
    () => {
        println!("[{}] [\x1b[92mINFO\x1b[0m]", time::Date::now(9));
    };
    ($($arg:tt)*) => {{
        println!("[{}] [\x1b[92mINFO\x1b[0m] {}", time::Date::now(9), format!($($arg)*));
    }};
}

#[macro_export]
macro_rules! warning {
    () => {
        println!("[{}] [\x1b[93mWARNING\x1b[0m]", time::Date::now(9));
    };
    ($($arg:tt)*) => {{
        println!("[{}] [\x1b[93mWARNING\x1b[0m] {}", time::Date::now(9), format!($($arg)*));
    }};
}

#[macro_export]
macro_rules! debug {
    () => {
        println!("[{}] [\x1b[94mDEBUG\x1b[0m]", time::Date::now(9));
    };
    ($($arg:tt)*) => {{
        println!("[{}] [\x1b[94mDEBUG\x1b[0m] {}", time::Date::now(9), format!($($arg)*));
    }};
}
