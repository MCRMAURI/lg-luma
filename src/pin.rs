//! PIN para entrar en Ajustes y para el menú de "mantener OK".
use crate::state::{Direction, State};

/// PIN universal: borra el PIN olvidado y permite crear otro.
pub const MASTER: &str = "0491";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Create,
    Settings,
    Hold,
    Options,
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub purpose: Purpose,
    /// Acción pendiente tras crear un PIN nuevo con el universal.
    then: Purpose,
    pub digits: [u8; 4],
    pub cursor: usize,
    pub wrong: bool,
}

impl Prompt {
    pub fn new(purpose: Purpose) -> Self {
        Self { purpose, then: Purpose::Create, digits: [0; 4], cursor: 0, wrong: false }
    }

    fn code(&self) -> String {
        self.digits.iter().map(|d| char::from(b'0' + d)).collect()
    }
}

impl State {
    pub fn pin_direction(&mut self, direction: Direction) {
        if let Some(p) = &mut self.pin_prompt {
            let i = p.cursor;
            match direction {
                Direction::Up => p.digits[i] = (p.digits[i] + 1) % 10,
                Direction::Down => p.digits[i] = (p.digits[i] + 9) % 10,
                Direction::Left => p.cursor = i.saturating_sub(1),
                Direction::Right => p.cursor = (i + 1).min(3),
            }
            p.wrong = false;
            self.dirty = true;
        }
    }

    /// Teclas numéricas del control o de un teclado.
    pub fn pin_type(&mut self, text: &str) {
        if let Some(p) = &mut self.pin_prompt {
            for digit in text.chars().filter_map(|c| c.to_digit(10)) {
                p.digits[p.cursor] = digit as u8;
                p.cursor = (p.cursor + 1).min(3);
            }
            p.wrong = false;
            self.dirty = true;
        }
    }

    /// OK. Devuelve `true` si cambió el PIN guardado.
    pub fn pin_confirm(&mut self) -> bool {
        self.dirty = true;
        let Some(mut p) = self.pin_prompt.take() else {
            return false;
        };
        let code = p.code();
        if p.purpose == Purpose::Create {
            self.preferences.pin = Some(code);
            self.pin_resume(p.then);
            return true;
        }
        if self.preferences.pin.as_deref() == Some(code.as_str()) {
            self.pin_resume(p.purpose);
            false
        } else if code == MASTER {
            self.preferences.pin = None;
            let mut next = Prompt::new(Purpose::Create);
            next.then = p.purpose;
            self.pin_prompt = Some(next);
            true
        } else {
            p.wrong = true;
            p.digits = [0; 4];
            p.cursor = 0;
            self.pin_prompt = Some(p);
            false
        }
    }

    pub fn pin_cancel(&mut self) {
        if let Some(p) = self.pin_prompt.take() {
            if p.purpose == Purpose::Settings || p.then == Purpose::Settings {
                self.open(0);
            }
            self.dirty = true;
        }
    }

    fn pin_resume(&mut self, purpose: Purpose) {
        match purpose {
            Purpose::Hold => self.hold_unlocked(),
            Purpose::Options => self.options_unlocked(),
            Purpose::Create | Purpose::Settings => {}
        }
    }
}
