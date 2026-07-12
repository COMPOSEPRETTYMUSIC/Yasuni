use crate::environment::World;
use crate::events::EventQueue;
use crate::simulation::SimulationTime;
use rand::seq::SliceRandom;
use rand::Rng;

pub type EntityId = u64;

#[derive(Clone, Copy)]
pub struct WorldBounds {
    pub width: f64,
    pub height: f64,
}

pub struct EntityUpdateContext<'a> {
    pub world: &'a mut World,
    pub events: &'a mut EventQueue,
    pub time: SimulationTime,
    pub id: EntityId,
    pub snapshots: &'a [EntitySnapshot],
    pub bounds: WorldBounds,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SnapshotKind {
    Tree,
    Insect,
    Animal,
}

#[derive(Clone, Copy)]
pub struct EntitySnapshot {
    pub id: EntityId,
    pub x: f64,
    pub y: f64,
    pub kind: SnapshotKind,
}

pub struct EntityManager {
    entities: Vec<Option<Entity>>,
}

impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_ids_stay_stable_after_removal() {
        let mut mgr = EntityManager::new();
        let first = mgr.add(Entity::Tree(Tree::new(0.0, 0.0, TreeSpecies::Shrub)));
        let second = mgr.add(Entity::Tree(Tree::new(1.0, 1.0, TreeSpecies::Shrub)));
        mgr.remove(first);
        let third = mgr.add(Entity::Tree(Tree::new(2.0, 2.0, TreeSpecies::Shrub)));
        assert_eq!(third, first);
        assert!(mgr.get(second).is_some());
        assert_eq!(mgr.len(), 2);
    }
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
        }
    }

    pub fn add(&mut self, entity: Entity) -> EntityId {
        if let Some(idx) = self.entities.iter().position(|slot| slot.is_none()) {
            self.entities[idx] = Some(entity);
            idx as EntityId
        } else {
            let id = self.entities.len() as EntityId;
            self.entities.push(Some(entity));
            id
        }
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(id as usize)?.as_ref()
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(id as usize)?.as_mut()
    }

    pub fn remove(&mut self, id: EntityId) {
        if let Some(slot) = self.entities.get_mut(id as usize) {
            *slot = None;
        }
    }

    pub fn len(&self) -> usize {
        self.entities.iter().filter(|slot| slot.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter().filter_map(|slot| slot.as_ref())
    }

    pub fn collect_snapshots(&self) -> Vec<EntitySnapshot> {
        self.entities
            .iter()
            .enumerate()
            .filter_map(|(idx, slot)| {
                let entity = slot.as_ref()?;
                let (x, y) = entity.get_position();
                let kind = match entity {
                    Entity::Tree(_) => SnapshotKind::Tree,
                    Entity::Insect(_) => SnapshotKind::Insect,
                    Entity::Animal(_) => SnapshotKind::Animal,
                    Entity::Cloud(_) => return None,
                };
                Some(EntitySnapshot {
                    id: idx as EntityId,
                    x,
                    y,
                    kind,
                })
            })
            .collect()
    }

    pub fn update(&mut self, world: &mut World, events: &mut EventQueue, rng: &mut impl Rng, time: SimulationTime) {
        let snapshots = self.collect_snapshots();
        let ids: Vec<EntityId> = snapshots.iter().map(|s| s.id).collect();
        let world_width = world.width as f64;
        let world_height = world.height as f64;

        for id in ids {
            if let Some(entity) = self.entities[id as usize].as_mut() {
                let mut ctx = EntityUpdateContext {
                    world,
                    events,
                    time,
                    id,
                    snapshots: &snapshots,
                    bounds: WorldBounds {
                        width: world_width,
                        height: world_height,
                    },
                };
                entity.update(&mut ctx, rng);
            }
        }
    }
}

pub fn ids_near(
    snapshots: &[EntitySnapshot],
    x: f64,
    y: f64,
    radius: f64,
    kind: SnapshotKind,
) -> Vec<EntityId> {
    let radius_sq = radius * radius;
    snapshots
        .iter()
        .filter(|s| {
            s.kind == kind
                && {
                    let dx = s.x - x;
                    let dy = s.y - y;
                    dx * dx + dy * dy <= radius_sq
                }
        })
        .map(|s| s.id)
        .collect()
}

#[derive(Clone, Debug)]
pub enum Entity {
    Tree(Tree),
    Insect(Insect),
    Animal(Animal),
    Cloud(Cloud),
}

impl Entity {
    pub fn get_position(&self) -> (f64, f64) {
        match self {
            Entity::Tree(t) => (t.x, t.y),
            Entity::Insect(i) => (i.x, i.y),
            Entity::Animal(a) => (a.x, a.y),
            Entity::Cloud(c) => (c.x, c.y),
        }
    }

    pub fn get_biomass(&self) -> Option<f64> {
        match self {
            Entity::Tree(t) => Some(t.biomass),
            Entity::Insect(i) => Some(i.energy),
            Entity::Animal(a) => Some(a.energy),
            Entity::Cloud(_) => None,
        }
    }

    pub fn update(&mut self, ctx: &mut EntityUpdateContext<'_>, rng: &mut impl Rng) {
        match self {
            Entity::Tree(t) => t.update(ctx.world, ctx.events, rng, ctx.time, ctx.id),
            Entity::Insect(i) => i.update(ctx, rng),
            Entity::Animal(a) => a.update(ctx, rng),
            Entity::Cloud(c) => c.update(ctx.world, ctx.events, rng, ctx.time, ctx.bounds),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tree {
    pub x: f64,
    pub y: f64,
    pub biomass: f64,
    pub max_biomass: f64,
    pub age: f64,
    pub root_biomass: f64,
    pub shoot_biomass: f64,
    pub pollination_count: u32,
    pub species: TreeSpecies,
}

#[derive(Clone, Debug)]
pub enum TreeSpecies {
    CanopyTree,
    UnderstoryTree,
    Shrub,
}

impl Tree {
    pub fn new(x: f64, y: f64, species: TreeSpecies) -> Self {
        let initial_biomass = match species {
            TreeSpecies::CanopyTree => 10.0,
            TreeSpecies::UnderstoryTree => 5.0,
            TreeSpecies::Shrub => 1.0,
        };
        let max_biomass = initial_biomass * 100.0;

        Self {
            x,
            y,
            biomass: initial_biomass,
            max_biomass,
            age: 0.0,
            root_biomass: initial_biomass * 0.3,
            shoot_biomass: initial_biomass * 0.7,
            pollination_count: 0,
            species,
        }
    }

    pub fn pollinate(&mut self) {
        self.pollination_count += 1;
    }

    pub fn update(&mut self, world: &mut World, events: &mut EventQueue, rng: &mut impl Rng, time: SimulationTime, id: EntityId) {
        self.age += time.seconds_per_tick / 86400.0;

        let patch = world.get_patch(self.x as usize, self.y as usize);
        let light = patch.light_intensity;
        let soil_moisture = patch.moisture;
        let nutrients = patch.nutrients;

        let growth_rate = self.calculate_growth_rate(light, soil_moisture, nutrients);
        let new_biomass = growth_rate * time.seconds_per_tick / 86400.0;

        if self.biomass + new_biomass <= self.max_biomass {
            self.biomass += new_biomass;
            self.root_biomass += new_biomass * 0.3;
            self.shoot_biomass += new_biomass * 0.7;
        }

        let water_needed = self.biomass * 0.01;
        world.consume_water(self.x as usize, self.y as usize, water_needed * time.seconds_per_tick / 86400.0);

        let nutrient_needed = self.biomass * 0.001;
        world.consume_nutrients(self.x as usize, self.y as usize, nutrient_needed * time.seconds_per_tick / 86400.0);

        let patch = world.get_patch_mut(self.x as usize, self.y as usize);
        patch.plant_biomass = self.biomass;

        if self.pollination_count >= 3 && rng.gen::<f64>() < 0.01 {
            events.push(crate::events::Event::Reproduction {
                entity_id: id,
                offspring: 1,
            });
            self.pollination_count = 0;
        }
    }

    fn calculate_growth_rate(&self, light: f64, moisture: f64, nutrients: f64) -> f64 {
        let light_factor = light.min(1.0);
        let moisture_factor = moisture.min(1.0);
        let nutrient_factor = (nutrients * 10.0).min(1.0);

        let species_factor = match self.species {
            TreeSpecies::CanopyTree => 1.0,
            TreeSpecies::UnderstoryTree => 0.75,
            TreeSpecies::Shrub => 0.5,
        };

        let limiting_factor = light_factor.min(moisture_factor).min(nutrient_factor);
        let base_growth = 0.1;
        base_growth * species_factor * limiting_factor * (1.0 - self.biomass / self.max_biomass)
    }
}

#[derive(Clone, Debug)]
pub struct Insect {
    pub x: f64,
    pub y: f64,
    pub energy: f64,
    pub max_energy: f64,
    pub speed: f64,
    pub insect_type: InsectType,
    pub age: f64,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
}

#[derive(Clone, Debug)]
pub enum InsectType {
    Bee,
    Ant,
    Butterfly,
    Beetle,
    Spider,
    Fly,
    Moth,
    Grasshopper,
}

impl Insect {
    pub fn new(x: f64, y: f64, insect_type: InsectType) -> Self {
        let (energy, max_energy, speed) = match insect_type {
            InsectType::Bee => (5.0, 15.0, 0.08),
            InsectType::Ant => (3.0, 10.0, 0.04),
            InsectType::Butterfly => (4.0, 12.0, 0.06),
            InsectType::Beetle => (8.0, 18.0, 0.05),
            InsectType::Spider => (12.0, 25.0, 0.09),
            InsectType::Fly => (2.0, 8.0, 0.07),
            InsectType::Moth => (3.0, 10.0, 0.05),
            InsectType::Grasshopper => (6.0, 15.0, 0.06),
        };

        Self {
            x,
            y,
            energy,
            max_energy,
            speed,
            insect_type,
            age: 0.0,
            target_x: None,
            target_y: None,
        }
    }

    pub fn update(&mut self, ctx: &mut EntityUpdateContext<'_>, rng: &mut impl Rng) {
        self.age += ctx.time.seconds_per_tick / 86400.0;

        let metabolic_rate = 0.1;
        self.energy -= metabolic_rate * ctx.time.seconds_per_tick / 86400.0;

        if self.energy <= 0.0 || self.age > 30.0 {
            ctx.events
                .push(crate::events::Event::EntityDied { entity_id: ctx.id });
            return;
        }

        self.move_toward_target(
            ctx.time.seconds_per_tick,
            rng,
            ctx.bounds.width,
            ctx.bounds.height,
        );

        match self.insect_type {
            InsectType::Bee | InsectType::Butterfly | InsectType::Moth => {
                self.pollinate_flowers(ctx.events, rng, ctx.id, ctx.snapshots)
            }
            InsectType::Spider => self.hunt_prey(ctx.events, rng, ctx.id, ctx.snapshots),
            InsectType::Ant | InsectType::Beetle | InsectType::Fly | InsectType::Grasshopper => {
                self.forage_plants(rng, ctx.snapshots)
            }
        }
    }

    fn move_toward_target(
        &mut self,
        dt: f64,
        rng: &mut impl Rng,
        world_width: f64,
        world_height: f64,
    ) {
        if let (Some(tx), Some(ty)) = (self.target_x, self.target_y) {
            let dx = tx - self.x;
            let dy = ty - self.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 0.1 {
                let move_dist = self.speed * dt;
                self.x += (dx / dist) * move_dist.min(dist);
                self.y += (dy / dist) * move_dist.min(dist);
            } else {
                self.target_x = None;
                self.target_y = None;
            }
        } else {
            let angle = rng.gen::<f64>() * 2.0 * std::f64::consts::PI;
            let move_dist = self.speed * dt;
            self.x += angle.cos() * move_dist;
            self.y += angle.sin() * move_dist;
        }
        self.x = self.x.clamp(0.0, world_width);
        self.y = self.y.clamp(0.0, world_height);
    }

    fn forage_plants(&mut self, rng: &mut impl Rng, snapshots: &[EntitySnapshot]) {
        let nearby_trees = ids_near(snapshots, self.x, self.y, 2.0, SnapshotKind::Tree);
        if !nearby_trees.is_empty() && rng.gen::<f64>() < 0.1 {
            self.energy = (self.energy + 2.0).min(self.max_energy);
        }
    }

    fn hunt_prey(
        &mut self,
        events: &mut EventQueue,
        rng: &mut impl Rng,
        id: EntityId,
        snapshots: &[EntitySnapshot],
    ) {
        let mut nearby_insects: Vec<EntityId> = ids_near(snapshots, self.x, self.y, 3.0, SnapshotKind::Insect);
        nearby_insects.retain(|&prey_id| prey_id != id);

        if let Some(&prey_id) = nearby_insects.choose(rng) {
            if rng.gen::<f64>() < 0.05 {
                self.energy = (self.energy + 10.0).min(self.max_energy);
                events.push(crate::events::Event::Predation {
                    predator_id: id,
                    prey_id,
                });
            }
        }
    }

    fn pollinate_flowers(
        &mut self,
        events: &mut EventQueue,
        rng: &mut impl Rng,
        id: EntityId,
        snapshots: &[EntitySnapshot],
    ) {
        let nearby_trees = ids_near(snapshots, self.x, self.y, 5.0, SnapshotKind::Tree);
        if let Some(&plant_id) = nearby_trees.choose(rng) {
            if rng.gen::<f64>() < 0.1 {
                events.push(crate::events::Event::Pollination {
                    pollinator_id: id,
                    plant_id,
                });
                self.energy = (self.energy + 1.0).min(self.max_energy);
            }
        }
    }

    pub fn get_name(&self) -> &str {
        match self.insect_type {
            InsectType::Bee => "Bee",
            InsectType::Ant => "Ant",
            InsectType::Butterfly => "Butterfly",
            InsectType::Beetle => "Beetle",
            InsectType::Spider => "Spider",
            InsectType::Fly => "Fly",
            InsectType::Moth => "Moth",
            InsectType::Grasshopper => "Grasshopper",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Animal {
    pub x: f64,
    pub y: f64,
    pub energy: f64,
    pub max_energy: f64,
    pub speed: f64,
    pub animal_type: AnimalType,
    pub age: f64,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
}

#[derive(Clone, Debug)]
pub enum AnimalType {
    Bird,
    Frog,
    Lizard,
    Monkey,
}

impl Animal {
    pub fn new(x: f64, y: f64, animal_type: AnimalType) -> Self {
        let (energy, max_energy, speed) = match animal_type {
            AnimalType::Bird => (20.0, 40.0, 0.15),
            AnimalType::Frog => (15.0, 30.0, 0.08),
            AnimalType::Lizard => (18.0, 35.0, 0.10),
            AnimalType::Monkey => (25.0, 50.0, 0.12),
        };

        Self {
            x,
            y,
            energy,
            max_energy,
            speed,
            animal_type,
            age: 0.0,
            target_x: None,
            target_y: None,
        }
    }

    pub fn update(&mut self, ctx: &mut EntityUpdateContext<'_>, rng: &mut impl Rng) {
        self.age += ctx.time.seconds_per_tick / 86400.0;

        let metabolic_rate = 0.2;
        self.energy -= metabolic_rate * ctx.time.seconds_per_tick / 86400.0;

        if self.energy <= 0.0 || self.age > 365.0 {
            ctx.events
                .push(crate::events::Event::EntityDied { entity_id: ctx.id });
            return;
        }

        self.move_toward_target(
            ctx.time.seconds_per_tick,
            rng,
            ctx.bounds.width,
            ctx.bounds.height,
        );

        match self.animal_type {
            AnimalType::Bird | AnimalType::Frog | AnimalType::Lizard => {
                self.hunt_insects(ctx.events, rng, ctx.id, ctx.snapshots)
            }
            AnimalType::Monkey => self.forage_fruits(rng, ctx.snapshots),
        }
    }

    fn move_toward_target(
        &mut self,
        dt: f64,
        rng: &mut impl Rng,
        world_width: f64,
        world_height: f64,
    ) {
        if let (Some(tx), Some(ty)) = (self.target_x, self.target_y) {
            let dx = tx - self.x;
            let dy = ty - self.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 0.1 {
                let move_dist = self.speed * dt;
                self.x += (dx / dist) * move_dist.min(dist);
                self.y += (dy / dist) * move_dist.min(dist);
            } else {
                self.target_x = None;
                self.target_y = None;
            }
        } else {
            let angle = rng.gen::<f64>() * 2.0 * std::f64::consts::PI;
            let move_dist = self.speed * dt;
            self.x += angle.cos() * move_dist;
            self.y += angle.sin() * move_dist;
        }
        self.x = self.x.clamp(0.0, world_width);
        self.y = self.y.clamp(0.0, world_height);
    }

    fn hunt_insects(
        &mut self,
        events: &mut EventQueue,
        rng: &mut impl Rng,
        id: EntityId,
        snapshots: &[EntitySnapshot],
    ) {
        let nearby_insects = ids_near(snapshots, self.x, self.y, 4.0, SnapshotKind::Insect);
        if let Some(&prey_id) = nearby_insects.choose(rng) {
            if rng.gen::<f64>() < 0.08 {
                self.energy = (self.energy + 15.0).min(self.max_energy);
                events.push(crate::events::Event::Predation {
                    predator_id: id,
                    prey_id,
                });
            }
        }
    }

    fn forage_fruits(&mut self, rng: &mut impl Rng, snapshots: &[EntitySnapshot]) {
        let nearby_trees = ids_near(snapshots, self.x, self.y, 3.0, SnapshotKind::Tree);
        if !nearby_trees.is_empty() && rng.gen::<f64>() < 0.1 {
            self.energy = (self.energy + 8.0).min(self.max_energy);
        }
    }

    pub fn get_name(&self) -> &str {
        match self.animal_type {
            AnimalType::Bird => "Bird",
            AnimalType::Frog => "Frog",
            AnimalType::Lizard => "Lizard",
            AnimalType::Monkey => "Monkey",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub x: f64,
    pub y: f64,
    pub moisture: f64,
    pub size: f64,
    pub wind_speed: f64,
    pub wind_direction: f64,
}

impl Cloud {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            moisture: 0.3,
            size: 25.0,
            wind_speed: 2.0,
            wind_direction: 0.0,
        }
    }

    pub fn update(
        &mut self,
        world: &mut World,
        events: &mut EventQueue,
        rng: &mut impl Rng,
        time: SimulationTime,
        bounds: WorldBounds,
    ) {
        self.x += self.wind_direction.cos() * self.wind_speed * time.seconds_per_tick;
        self.y += self.wind_direction.sin() * self.wind_speed * time.seconds_per_tick;
        self.x = self.x.clamp(0.0, bounds.width);
        self.y = self.y.clamp(0.0, bounds.height);

        let patch = world.get_patch(self.x as usize, self.y as usize);
        if patch.humidity > 0.8 {
            self.moisture = (self.moisture + 0.01 * time.seconds_per_tick / 60.0).min(1.0);
        }

        if self.moisture > 0.7 && rng.gen::<f64>() < 0.1 {
            let intensity = self.moisture;
            world.add_rainfall(self.x as usize, self.y as usize, self.size, intensity);
            self.moisture *= 0.5;
            events.push(crate::events::Event::Rainfall {
                x: self.x,
                y: self.y,
                intensity,
            });
        }
    }
}
