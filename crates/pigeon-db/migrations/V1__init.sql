CREATE TABLE webhook_provider_types (
    id          INTEGER PRIMARY KEY,
    code        TEXT    NOT NULL UNIQUE,
    name        TEXT    NOT NULL,
    created_at  TEXT    NOT NULL,
    created_by  TEXT    NOT NULL,
    updated_at  TEXT    NOT NULL,
    updated_by  TEXT    NOT NULL
);

CREATE TABLE webhooks (
    id                       INTEGER PRIMARY KEY,
    url                      TEXT    NOT NULL UNIQUE,
    webhook_provider_type_id INTEGER NOT NULL REFERENCES webhook_provider_types(id),
    created_at               TEXT    NOT NULL,
    created_by               TEXT    NOT NULL,
    updated_at               TEXT    NOT NULL,
    updated_by               TEXT    NOT NULL
);

CREATE INDEX idx_webhooks_provider_type ON webhooks(webhook_provider_type_id);
