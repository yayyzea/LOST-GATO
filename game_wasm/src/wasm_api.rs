//! Antarmuka JavaScript untuk UI nanti. Semua data lewat string JSON.

use wasm_bindgen::prelude::*;

use crate::game::config::GameConfig;
use crate::game::map::Map;
use crate::game::shell::{Command, Game, GameInput, SaveData};

fn js_error<E: std::fmt::Debug>(error: E) -> JsValue {
    JsValue::from_str(&format!("{error:?}"))
}

#[wasm_bindgen]
pub struct GameHandle {
    game: Game,
}

#[wasm_bindgen]
impl GameHandle {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<GameHandle, JsValue> {
        let game = Game::new(Map::placeholder(), GameConfig::default()).map_err(js_error)?;
        Ok(GameHandle { game })
    }

    /// "start", "pause", "resume", "restart", atau "menu". Mengembalikan daftar event (JSON).
    pub fn command(&mut self, name: &str) -> Result<String, JsValue> {
        let command = Command::parse(name).ok_or_else(|| JsValue::from_str("perintah tidak dikenal"))?;
        serde_json::to_string(&self.game.command(command)).map_err(js_error)
    }

    /// `input_json`: {"dx":-1,"dy":0,"run":false,"jump":false,"interact":false}.
    pub fn update(&mut self, input_json: &str, dt: f32) -> Result<String, JsValue> {
        let input: GameInput = serde_json::from_str(input_json).map_err(js_error)?;
        let events = self.game.update(&input, dt).map_err(js_error)?;
        serde_json::to_string(&events).map_err(js_error)
    }

    pub fn snapshot(&self) -> Result<String, JsValue> {
        let snapshot = self.game.snapshot().map_err(js_error)?;
        serde_json::to_string(&snapshot).map_err(js_error)
    }

    pub fn save_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.game.save_data()).map_err(js_error)
    }

    pub fn load_json(&mut self, json: &str) -> Result<(), JsValue> {
        let save: SaveData = serde_json::from_str(json).map_err(js_error)?;
        self.game.load(&save).map_err(js_error)
    }

    pub fn analysis_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.game.analysis()).map_err(js_error)
    }
}
