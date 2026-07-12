use rand::Rng;

pub struct World {
    pub width: usize,
    pub height: usize,
    pub patches: Vec<Vec<EnvironmentPatch>>,
}

#[derive(Clone, Debug)]
pub struct EnvironmentPatch {
    pub temperature: f64,
    pub humidity: f64,
    pub moisture: f64,
    pub nutrients: f64,
    pub light_intensity: f64,
    pub organic_matter: f64,
    pub plant_biomass: f64,
}

impl Default for EnvironmentPatch {
    fn default() -> Self {
        Self::new()
    }
}

impl EnvironmentPatch {
    pub fn new() -> Self {
        Self {
            temperature: 26.0,
            humidity: 0.85,
            moisture: 0.5,
            nutrients: 0.3,
            light_intensity: 0.3,
            organic_matter: 0.0,
            plant_biomass: 0.0,
        }
    }
}

impl World {
    pub fn new(width: usize, height: usize) -> Self {
        let mut patches = Vec::new();
        for _ in 0..height {
            let mut row = Vec::new();
            for _ in 0..width {
                row.push(EnvironmentPatch::new());
            }
            patches.push(row);
        }

        Self {
            width,
            height,
            patches,
        }
    }

    pub fn get_patch(&self, x: usize, y: usize) -> &EnvironmentPatch {
        if self.width == 0 || self.height == 0 {
            panic!("world has zero size");
        }
        let x = x.min(self.width - 1);
        let y = y.min(self.height - 1);
        &self.patches[y][x]
    }

    pub fn get_patch_mut(&mut self, x: usize, y: usize) -> &mut EnvironmentPatch {
        if self.width == 0 || self.height == 0 {
            panic!("world has zero size");
        }
        let x = x.min(self.width - 1);
        let y = y.min(self.height - 1);
        &mut self.patches[y][x]
    }

    pub fn update(&mut self, rng: &mut impl Rng) {
        for y in 0..self.height {
            for x in 0..self.width {
                let patch = &mut self.patches[y][x];

                let temp_variation = (rng.gen::<f64>() - 0.5) * 2.0;
                patch.temperature = (patch.temperature + temp_variation * 0.1).clamp(20.0, 30.0);

                patch.humidity = (patch.humidity * 0.99 + 0.85 * 0.01).clamp(0.7, 0.95);

                patch.moisture = (patch.moisture * 0.998).max(0.2);

                if patch.organic_matter > 0.0 {
                    let decay_rate = 0.001;
                    let decayed = patch.organic_matter * decay_rate;
                    patch.organic_matter -= decayed;
                    patch.nutrients = (patch.nutrients + decayed * 0.5).min(1.0);
                }

                patch.light_intensity = 0.3 + (rng.gen::<f64>() - 0.5) * 0.1;
            }
        }
    }

    pub fn add_rainfall(&mut self, center_x: usize, center_y: usize, radius: f64, intensity: f64) {
        let radius_sq = radius * radius;
        for y in 0..self.height {
            for x in 0..self.width {
                let dx = x as f64 - center_x as f64;
                let dy = y as f64 - center_y as f64;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= radius_sq {
                    let patch = &mut self.patches[y][x];
                    let falloff = 1.0 - (dist_sq / radius_sq);
                    patch.moisture = (patch.moisture + intensity * falloff * 0.3).min(1.0);
                    patch.humidity = (patch.humidity + intensity * falloff * 0.2).min(1.0);
                    patch.temperature = (patch.temperature - intensity * falloff * 2.0).max(20.0);
                }
            }
        }
    }

    pub fn add_organic_matter(&mut self, x: usize, y: usize, amount: f64) {
        let patch = self.get_patch_mut(x, y);
        patch.organic_matter += amount;
    }

    pub fn consume_water(&mut self, x: usize, y: usize, amount: f64) {
        let patch = self.get_patch_mut(x, y);
        patch.moisture = (patch.moisture - amount / 100.0).max(0.0);
    }

    pub fn consume_nutrients(&mut self, x: usize, y: usize, amount: f64) {
        let patch = self.get_patch_mut(x, y);
        patch.nutrients = (patch.nutrients - amount).max(0.0);
    }

    pub fn get_metrics(&self) -> EnvironmentMetrics {
        let mut total_temp = 0.0;
        let mut total_humidity = 0.0;
        let mut total_moisture = 0.0;
        let mut count = 0;

        for row in &self.patches {
            for patch in row {
                total_temp += patch.temperature;
                total_humidity += patch.humidity;
                total_moisture += patch.moisture;
                count += 1;
            }
        }

        EnvironmentMetrics {
            avg_temperature: total_temp / count as f64,
            avg_humidity: total_humidity / count as f64,
            avg_soil_moisture: total_moisture / count as f64,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EnvironmentMetrics {
    pub avg_temperature: f64,
    pub avg_humidity: f64,
    pub avg_soil_moisture: f64,
}
