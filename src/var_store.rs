use ahash::AHashMap as HashMap;
use chrono::Timelike;
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Clone)]
pub struct VarStore {
    var_names: Arc<RwLock<HashMap<String, Arc<str>>>>,
    vars: Arc<RwLock<HashMap<Arc<str>, String>>>,
    history: Arc<RwLock<HashMap<Arc<str>, u8>>>,
}

impl VarStore {
    pub fn new() -> Self {
        VarStore {
            var_names: Arc::new(RwLock::new(HashMap::default())),
            vars: Arc::new(RwLock::new(HashMap::default())),
            history: Arc::new(RwLock::new(HashMap::default())),
        }
    }

    pub fn create_var(&self, value: String) -> Arc<str> {
        let var_name: Arc<str> = uuid::Uuid::new_v4().to_string().into();

        self.var_names
            .write()
            .insert(var_name.to_string(), var_name.clone());

        self.vars.write().insert(var_name.clone(), value);
        self.history
            .write()
            .insert(var_name.clone(), chrono::Utc::now().minute() as u8);

        #[cfg(debug_assertions)]
        tracing::debug!(
            "Created var: {} at minute: {}",
            var_name,
            chrono::Utc::now().minute()
        );

        var_name
    }

    pub fn get_var(&self, var_name_str: String) -> Option<String> {
        let var_name: Arc<str> = self.var_names.read().get(&var_name_str)?.clone();
        self.vars.read().get(&var_name).cloned()
    }

    pub fn set_var(&self, var_name_str: String, value: String) -> bool {
        let var_name: Arc<str> = match self.var_names.read().get(&var_name_str) {
            Some(name) => name.clone(),
            None => return false,
        };

        self.vars.write().insert(var_name.clone(), value);
        self.history
            .write()
            .insert(var_name.clone(), chrono::Utc::now().minute() as u8);

        #[cfg(debug_assertions)]
        tracing::debug!(
            "Updated var: {} at minute: {}",
            var_name,
            chrono::Utc::now().minute()
        );

        true
    }

    pub fn clean_older_than(&self, minutes: u8) {
        let current_minute: u8 = chrono::Utc::now().minute() as u8 + 60;

        let old_vars: Vec<Arc<str>> = self
            .history
            .read()
            .iter()
            .filter_map(|(var_name, &minute)| {
                let diff = (current_minute - minute) % 60;
                if diff > minutes {
                    Some(var_name.clone())
                } else {
                    None
                }
            })
            .collect();

        #[cfg(debug_assertions)]
        tracing::debug!(
            "[{}] Cleaning vars older than {} minutes: {:?}",
            chrono::Utc::now().minute(),
            minutes,
            old_vars
        );

        let mut var_names_guard = self.var_names.write();
        let mut vars_guard = self.vars.write();
        let mut history_guard = self.history.write();

        for var_name in old_vars {
            var_names_guard.remove(&var_name.to_string());
            vars_guard.remove(&var_name);
            history_guard.remove(&var_name);
        }
    }
}
