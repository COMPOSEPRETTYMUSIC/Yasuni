use crate::events::Event;
use crate::simulation::SimulationTime;
use crate::environment::EnvironmentMetrics;
use chrono::Utc;
use serde::{Deserialize, Serialize};

pub struct Logger {
    logs: Vec<LogEntry>,
    max_logs: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub simulation_time: String,
    pub log_type: LogType,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LogType {
    Event,
    Metric,
    System,
}

impl Default for Logger {
    fn default() -> Self {
        Self::new()
    }
}

impl Logger {
    pub fn new() -> Self {
        Self {
            logs: Vec::new(),
            max_logs: 10000,
        }
    }

    pub fn log_system(&mut self, message: &str, time: SimulationTime) {
        self.add_log(LogType::System, message, None, time);
    }

    pub fn log_event(&mut self, event: &Event, time: SimulationTime, entities: &crate::entities::EntityManager) {
        let message = match event {
            Event::EntityDied { entity_id } => {
                if let Some(entity) = entities.get(*entity_id) {
                    let name = match entity {
                        crate::entities::Entity::Tree(_) => "Tree",
                        crate::entities::Entity::Insect(i) => i.get_name(),
                        crate::entities::Entity::Animal(a) => a.get_name(),
                        crate::entities::Entity::Cloud(_) => "Cloud",
                    };
                    format!("{name}(id={entity_id}) died")
                } else {
                    format!("Entity(id={entity_id}) died")
                }
            }
            Event::Pollination { pollinator_id, plant_id } => {
                let pollinator_name = entities
                    .get(*pollinator_id)
                    .and_then(|e| match e {
                        crate::entities::Entity::Insect(i) => Some(i.get_name()),
                        _ => None,
                    })
                    .unwrap_or("Unknown");
                format!("{pollinator_name}(id={pollinator_id}) pollinated Plant(id={plant_id})")
            }
            Event::Predation { predator_id, prey_id } => {
                let predator_name = entities
                    .get(*predator_id)
                    .and_then(|e| match e {
                        crate::entities::Entity::Insect(i) => Some(i.get_name()),
                        crate::entities::Entity::Animal(a) => Some(a.get_name()),
                        _ => None,
                    })
                    .unwrap_or("Unknown");
                let prey_name = entities
                    .get(*prey_id)
                    .and_then(|e| match e {
                        crate::entities::Entity::Insect(i) => Some(i.get_name()),
                        crate::entities::Entity::Animal(a) => Some(a.get_name()),
                        _ => None,
                    })
                    .unwrap_or("Unknown");
                format!("{predator_name}(id={predator_id}) ate {prey_name}(id={prey_id})")
            }
            Event::Reproduction { entity_id, offspring } => {
                if let Some(entity) = entities.get(*entity_id) {
                    let name = match entity {
                        crate::entities::Entity::Tree(_) => "Tree",
                        crate::entities::Entity::Insect(i) => i.get_name(),
                        crate::entities::Entity::Animal(a) => a.get_name(),
                        crate::entities::Entity::Cloud(_) => "Cloud",
                    };
                    format!("{name}(id={entity_id}) reproduced (offspring={offspring})")
                } else {
                    format!("Entity(id={entity_id}) reproduced (offspring={offspring})")
                }
            }
            Event::Rainfall { x, y, intensity } => {
                format!("Rainfall at ({x:.1}, {y:.1}) with intensity {intensity:.2}")
            }
        };

        self.add_log(LogType::Event, &message, None, time);
    }

    pub fn log_metrics(&mut self, metrics: &EnvironmentMetrics, time: SimulationTime) {
        let message = format!(
            "humidity={:.0}% temp={:.1}°C soil_moisture={:.2}",
            metrics.avg_humidity * 100.0,
            metrics.avg_temperature,
            metrics.avg_soil_moisture
        );

        let data = serde_json::json!({
            "humidity": metrics.avg_humidity,
            "temperature": metrics.avg_temperature,
            "soil_moisture": metrics.avg_soil_moisture,
        });

        self.add_log(LogType::Metric, &message, Some(data), time);
    }

    fn add_log(&mut self, log_type: LogType, message: &str, data: Option<serde_json::Value>, time: SimulationTime) {
        let entry = LogEntry {
            timestamp: Utc::now().to_rfc3339(),
            simulation_time: time.format_time(),
            log_type,
            message: message.to_string(),
            data,
        };

        self.logs.push(entry);

        if self.logs.len() > self.max_logs {
            self.logs.remove(0);
        }
    }

    pub fn get_logs(&self) -> &[LogEntry] {
        &self.logs
    }

    pub fn export_csv(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut wtr = csv::Writer::from_path(path)?;
        wtr.write_record(["timestamp", "simulation_time", "type", "message", "data"])?;

        for entry in &self.logs {
            let data_str = entry
                .data
                .as_ref()
                .map(|v| serde_json::to_string(v).unwrap_or_default())
                .unwrap_or_default();
            let log_type = format!("{:?}", entry.log_type);
            wtr.write_record([
                &entry.timestamp,
                &entry.simulation_time,
                &log_type,
                &entry.message,
                &data_str,
            ])?;
        }

        wtr.flush()?;
        Ok(())
    }

    pub fn export_json(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.logs)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}
