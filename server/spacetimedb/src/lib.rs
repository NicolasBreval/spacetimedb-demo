use spacetimedb::{table, reducer, ReducerContext, Table};

//#region TABLE DEFINITIONS

#[table(public, accessor = sensor)]
pub struct Sensor {
    #[primary_key]
    pub sensor_id: String,
    pub sensor_type: String,
    pub value: f32,
    pub unit: String,
    pub lat: f32,
    pub lng: f32,
    pub timestamp: u64,
}

//#endregion

//#region REDUCERS

#[reducer]
pub fn update_sensor(ctx: &ReducerContext, data: Sensor) {
    let sensor_table = ctx.db.sensor();

    // Check if the sensor already exists in the database
    if sensor_table.sensor_id().find(&data.sensor_id).is_some() {
        // Update the row with the new data
        sensor_table.sensor_id().update(data);
    } else {
        // If new ID is sent, register the sensor automatically
        sensor_table.insert(data);
    }
}

//#endregion