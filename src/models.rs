struct component {
    name: String,
    cost: rust_decimal::Decimal,
    vendor: String,
    date: chrono::NaiveDate,
    notes: String,
}

struct maintenance {
    task: String,
    interval_num: u64,
    interval_period: IntervalPeriod,
    maintenance_date: chrono::NaiveDate,
    next_maintenance_date: chrono::NaiveDate,
    cost: rust_decimal::Decimal,
}

struct parts {
    name: String,
    cost: rust_decimal::Decimal,
    store: String,
    notes: String,
}

enum IntervalPeriod {
    Day,
    Week,
    Month,
    Year,
}
