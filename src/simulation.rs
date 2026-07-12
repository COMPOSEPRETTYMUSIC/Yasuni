use crate::entities::*;
use crate::environment::*;
use crate::events::*;
use crate::logging::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::time::{Duration, Instant};

pub struct Simulation {
    pub world: World,
    pub entities: EntityManager,
    pub event_queue: EventQueue,
    pub logger: Logger,
    pub rng: StdRng,
    pub time: SimulationTime,
    pub is_paused: bool,
    pub tick_speed: f64,
    last_tick: Instant,
}

#[derive(Clone, Copy, Debug)]
pub struct SimulationTime {
    pub total_ticks: u64,
    pub seconds_per_tick: f64,
    pub current_time: f64,
}

impl SimulationTime {
    pub fn new(seconds_per_tick: f64) -> Self {
        Self {
            total_ticks: 0,
            seconds_per_tick,
            current_time: 0.0,
        }
    }

    pub fn tick(&mut self) {
        self.total_ticks += 1;
        self.current_time += self.seconds_per_tick;
    }

    pub fn format_time(&self) -> String {
        let hours = (self.current_time / 3600.0) as u64;
        let minutes = ((self.current_time % 3600.0) / 60.0) as u64;
        let seconds = (self.current_time % 60.0) as u64;
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }
}

impl Simulation {
    pub fn new(width: usize, height: usize, seed: Option<u64>) -> Self {
        let mut rng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_entropy(),
        };

        let world = World::new(width, height);
        let mut entities = EntityManager::new();
        let event_queue = EventQueue::new();
        let mut logger = Logger::new();
        let time = SimulationTime::new(60.0);

        Self::spawn_initial_entities(&mut entities, &mut rng, width, height);

        logger.log_system("Simulation started", time);

        Self {
            world,
            entities,
            event_queue,
            logger,
            rng,
            time,
            is_paused: false,
            tick_speed: 1.0,
            last_tick: Instant::now(),
        }
    }

    fn spawn_initial_entities(
        entities: &mut EntityManager,
        rng: &mut impl Rng,
        width: usize,
        height: usize,
    ) {
        let w = width as f64;
        let h = height as f64;

        for _ in 0..10 {
            let x = rng.gen::<f64>() * w;
            let y = rng.gen::<f64>() * h;
            let species = match rng.gen::<f64>() {
                x if x < 0.3 => TreeSpecies::CanopyTree,
                x if x < 0.7 => TreeSpecies::UnderstoryTree,
                _ => TreeSpecies::Shrub,
            };
            entities.add(Entity::Tree(Tree::new(x, y, species)));
        }

        for _ in 0..50 {
            let x = rng.gen::<f64>() * w;
            let y = rng.gen::<f64>() * h;
            let insect_type = match rng.gen::<f64>() {
                x if x < 0.15 => InsectType::Bee,
                x if x < 0.25 => InsectType::Ant,
                x if x < 0.35 => InsectType::Butterfly,
                x if x < 0.45 => InsectType::Beetle,
                x if x < 0.55 => InsectType::Spider,
                x if x < 0.65 => InsectType::Fly,
                x if x < 0.75 => InsectType::Moth,
                _ => InsectType::Grasshopper,
            };
            entities.add(Entity::Insect(Insect::new(x, y, insect_type)));
        }

        for _ in 0..15 {
            let x = rng.gen::<f64>() * w;
            let y = rng.gen::<f64>() * h;
            let animal_type = match rng.gen::<f64>() {
                x if x < 0.3 => AnimalType::Bird,
                x if x < 0.6 => AnimalType::Frog,
                x if x < 0.8 => AnimalType::Lizard,
                _ => AnimalType::Monkey,
            };
            entities.add(Entity::Animal(Animal::new(x, y, animal_type)));
        }

        for _ in 0..3 {
            let x = rng.gen::<f64>() * w;
            let y = rng.gen::<f64>() * h;
            entities.add(Entity::Cloud(Cloud::new(x, y)));
        }
    }

    pub fn update(&mut self) {
        if self.is_paused {
            return;
        }

        let elapsed = self.last_tick.elapsed();
        let tick_interval = Duration::from_secs_f64(0.1 / self.tick_speed);

        if elapsed < tick_interval {
            return;
        }

        self.last_tick = Instant::now();
        self.time.tick();

        self.world.update(&mut self.rng);

        self.entities
            .update(&mut self.world, &mut self.event_queue, &mut self.rng, self.time);

        while let Some(event) = self.event_queue.pop() {
            self.logger.log_event(&event, self.time, &self.entities);
            self.handle_event(&event);
        }

        if self.time.total_ticks % 10 == 0 {
            self.log_metrics();
        }
    }

    fn handle_event(&mut self, event: &Event) {
        match event {
            Event::EntityDied { entity_id } => {
                if let Some(entity) = self.entities.get(*entity_id) {
                    if let Some(biomass) = entity.get_biomass() {
                        let pos = entity.get_position();
                        self.world
                            .add_organic_matter(pos.0 as usize, pos.1 as usize, biomass);
                    }
                }
                self.entities.remove(*entity_id);
            }
            Event::Pollination { plant_id, .. } => {
                if let Some(Entity::Tree(tree)) = self.entities.get_mut(*plant_id) {
                    tree.pollinate();
                }
            }
            Event::Predation { prey_id, .. } => {
                if let Some(entity) = self.entities.get(*prey_id) {
                    if let Some(biomass) = entity.get_biomass() {
                        let pos = entity.get_position();
                        self.world
                            .add_organic_matter(pos.0 as usize, pos.1 as usize, biomass);
                    }
                    self.entities.remove(*prey_id);
                }
            }
            Event::Reproduction { entity_id, offspring } => {
                if let Some(Entity::Tree(parent)) = self.entities.get(*entity_id).cloned() {
                    let w = self.world.width as f64;
                    let h = self.world.height as f64;
                    for _ in 0..*offspring {
                        let offset_x = (self.rng.gen::<f64>() - 0.5) * 5.0;
                        let offset_y = (self.rng.gen::<f64>() - 0.5) * 5.0;
                        let x = (parent.x + offset_x).clamp(0.0, w);
                        let y = (parent.y + offset_y).clamp(0.0, h);
                        self.entities
                            .add(Entity::Tree(Tree::new(x, y, parent.species.clone())));
                    }
                }
            }
            Event::Rainfall { .. } => {}
        }
    }

    fn log_metrics(&mut self) {
        let metrics = self.world.get_metrics();
        self.logger.log_metrics(&metrics, self.time);
    }

    pub fn toggle_pause(&mut self) {
        self.is_paused = !self.is_paused;
    }

    pub fn set_tick_speed(&mut self, speed: f64) {
        self.tick_speed = speed.clamp(0.1, 10.0);
    }
}
