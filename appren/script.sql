CREATE TABLE company (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    primary_color VARCHAR(7) NOT NULL,
    secondary_color VARCHAR(7) NOT NULL
);

CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    first_name VARCHAR(255) NOT NULL,
    last_name VARCHAR(255) NOT NULL,
    password VARCHAR(255) NOT NULL,
    company_id INTEGER NOT NULL REFERENCES company(id)
);

CREATE TABLE vehicle (
    id SERIAL PRIMARY KEY,
    model VARCHAR(255) NOT NULL,
    purchase_date DATE NOT NULL,
    company_id INTEGER NOT NULL REFERENCES company(id)
);

CREATE TABLE vehicle_assignment (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id),
    vehicle_id INTEGER NOT NULL REFERENCES vehicle(id),
    start_date DATE NOT NULL,
    end_date DATE,
    start_km INTEGER NOT NULL,
    end_km INTEGER,
    start_condition TEXT NOT NULL,
    end_condition TEXT,
    start_photo VARCHAR(255),
    end_photo VARCHAR(255)
);
