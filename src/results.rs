use bevy::prelude::*;

use crate::{level::LevelPhase, timer::LevelTimer};

#[derive(Component)]
struct ResultScreen;

#[derive(Resource, Default)]
pub struct Results {
    pub total_time_last: Option<f32>,
    pub total_time_best: Option<f32>
}

pub struct ResultScreenPlugin;
impl Plugin for ResultScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Results>()
            .add_systems(OnEnter(LevelPhase::Results), get_total_times);
    } 

}

fn get_total_times(
    mut results: ResMut<Results>,
    level_timer: Res<LevelTimer>,
){
    let total: f32 = level_timer.best_time.values().sum();
    results.total_time_best = Some(total);
    let total: f32 = level_timer.last_time.values().sum();
    results.total_time_last = Some(total);
}
