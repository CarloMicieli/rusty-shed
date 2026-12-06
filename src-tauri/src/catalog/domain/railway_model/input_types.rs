//! Input types for creating rolling stock and related entities.
//!
//! These types are value objects that model the input data for rolling stock creation.
//! They are part of the domain layer as they represent domain concepts, not application
//! infrastructure or presentation details.

/// Input for creating a rolling stock.
#[derive(Debug, Clone)]
pub enum CreateRollingStockInput {
    /// Locomotive-specific input fields.
    Locomotive {
        /// Railway company identifier as a string.
        railway_company_id: String,
        /// Friendly name of the rolling stock.
        friendly_name: String,
        /// Series code of the rolling stock.
        series_code: String,
        /// Road number of the rolling stock.
        road_number: String,
        /// Series of the rolling stock.
        series: Option<String>,
        /// Depot of the rolling stock.
        depot: Option<String>,
        /// Livery of the rolling stock.
        livery: Option<String>,
        /// Type of the locomotive.
        locomotive_type: String,
        /// Indicates if the locomotive is a dummy.
        is_dummy: Option<bool>,
        /// Control type of the locomotive.
        control: Option<String>,
        /// DCC interface of the locomotive.
        dcc_interface: Option<String>,
        /// Length over buffers of the rolling stock.
        length_over_buffers: Option<LengthOverBuffersInput>,
        /// Technical specifications of the rolling stock.
        technical_specifications: Option<TechnicalSpecificationsInput>,
    },
    /// Passenger car-specific input fields.
    PassengerCar {
        /// Railway company identifier as a string.
        railway_company_id: String,
        /// Friendly name of the rolling stock.
        friendly_name: String,
        /// Series code of the rolling stock.
        series_code: String,
        /// Road number of the rolling stock.
        road_number: Option<String>,
        /// Series of the rolling stock.
        series: Option<String>,
        /// Livery of the rolling stock.
        livery: Option<String>,
        /// Type of the passenger car.
        passenger_car_type: String,
        /// Service level of the passenger car.
        service_level: Option<String>,
        /// Length over buffers of the rolling stock.
        length_over_buffers: Option<LengthOverBuffersInput>,
        /// Technical specifications of the rolling stock.
        technical_specifications: Option<TechnicalSpecificationsInput>,
    },
    /// Freight car-specific input fields.
    FreightCar {
        /// Railway company identifier as a string.
        railway_company_id: String,
        /// Friendly name of the rolling stock.
        friendly_name: String,
        /// Series code of the rolling stock.
        series_code: String,
        /// Road number of the rolling stock.
        road_number: Option<String>,
        /// Series of the rolling stock.
        series: Option<String>,
        /// Livery of the rolling stock.
        livery: Option<String>,
        /// Type of the freight car.
        freight_car_type: Option<String>,
        /// Length over buffers of the rolling stock.
        length_over_buffers: Option<LengthOverBuffersInput>,
        /// Technical specifications of the rolling stock.
        technical_specifications: Option<TechnicalSpecificationsInput>,
    },
    /// Railcar-specific input fields.
    Railcar {
        /// Railway company identifier as a string.
        railway_company_id: String,
        /// Friendly name of the rolling stock.
        friendly_name: String,
        /// Series code of the rolling stock.
        series_code: String,
        /// Road number of the rolling stock.
        road_number: Option<String>,
        /// Series of the rolling stock.
        series: Option<String>,
        /// Depot of the rolling stock.
        depot: Option<String>,
        /// Livery of the rolling stock.
        livery: Option<String>,
        /// Type of the railcar.
        railcar_type: Option<String>,
        /// Indicates if the railcar is a dummy.
        is_dummy: Option<bool>,
        /// Control type of the railcar.
        control: Option<String>,
        /// DCC interface of the railcar.
        dcc_interface: Option<String>,
        /// Length over buffers of the rolling stock.
        length_over_buffers: Option<LengthOverBuffersInput>,
        /// Technical specifications of the rolling stock.
        technical_specifications: Option<TechnicalSpecificationsInput>,
    },
    /// Electric multiple unit-specific input fields.
    ElectricMultipleUnit {
        /// Railway company identifier as a string.
        railway_company_id: String,
        /// Friendly name of the rolling stock.
        friendly_name: String,
        /// Series code of the rolling stock.
        series_code: String,
        /// Road number of the rolling stock.
        road_number: Option<String>,
        /// Series of the rolling stock.
        series: Option<String>,
        /// Depot of the rolling stock.
        depot: Option<String>,
        /// Livery of the rolling stock.
        livery: Option<String>,
        /// Type of the electric multiple unit.
        electric_multiple_unit_type: String,
        /// Indicates if the electric multiple unit is a dummy.
        is_dummy: Option<bool>,
        /// Control type of the electric multiple unit.
        control: Option<String>,
        /// DCC interface of the electric multiple unit.
        dcc_interface: Option<String>,
        /// Length over buffers of the rolling stock.
        length_over_buffers: Option<LengthOverBuffersInput>,
        /// Technical specifications of the rolling stock.
        technical_specifications: Option<TechnicalSpecificationsInput>,
    },
}

/// Length measurements over buffers for a rolling stock item.
#[derive(Debug, Clone)]
pub struct LengthOverBuffersInput {
    /// Length in millimeters.
    pub millimeters: Option<f64>,
    /// Length in inches.
    pub inches: Option<f64>,
}

/// Optional technical specifications for a rolling stock item.
#[derive(Debug, Clone)]
pub struct TechnicalSpecificationsInput {
    /// Minimum radius in millimeters.
    pub minimum_radius: Option<f64>,
    /// Coupling details.
    pub coupling: Option<CouplingInput>,
    /// Indicates if a flywheel is fitted.
    pub flywheel_fitted: Option<String>,
    /// Body shell details.
    pub body_shell: Option<String>,
    /// Chassis details.
    pub chassis: Option<String>,
    /// Interior lights details.
    pub interior_lights: Option<String>,
    /// Lights details.
    pub lights: Option<String>,
    /// Sprung buffers details.
    pub sprung_buffers: Option<String>,
}

/// Coupling details for technical specifications.
#[derive(Debug, Clone)]
pub struct CouplingInput {
    /// Socket type of the coupling.
    pub socket: String,
    /// Optional coupling behaviours.
    pub close_couplers: Option<String>,
    /// Optional digital shunting details.
    pub digital_shunting: Option<String>,
}
