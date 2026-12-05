-- Esquema inicial do banco local. Datas em milissegundos Unix (UTC).
-- Nada se apaga de verdade: linhas com deleted_at vão para a lixeira.

CREATE TABLE projects (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    keyword     TEXT NOT NULL DEFAULT '',
    location    TEXT NOT NULL DEFAULT '',
    niche       TEXT,
    status      TEXT NOT NULL DEFAULT 'rascunho',
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    deleted_at  INTEGER
);

CREATE TABLE runs (
    id           INTEGER PRIMARY KEY,
    project_id   INTEGER NOT NULL REFERENCES projects(id),
    started_at   INTEGER NOT NULL,
    finished_at  INTEGER,
    status       TEXT NOT NULL DEFAULT 'rodando',
    places_seen  INTEGER NOT NULL DEFAULT 0,
    leads_added  INTEGER NOT NULL DEFAULT 0,
    errors       INTEGER NOT NULL DEFAULT 0,
    note         TEXT
);
CREATE INDEX runs_project ON runs(project_id, started_at);

-- O negócio único. O mesmo pet shop em dois projetos é uma linha só aqui.
CREATE TABLE businesses (
    id            INTEGER PRIMARY KEY,
    place_key     TEXT NOT NULL UNIQUE,
    feature_id    TEXT,
    cid           TEXT,
    name          TEXT NOT NULL,
    category      TEXT,
    address       TEXT,
    neighborhood  TEXT,
    city          TEXT,
    state         TEXT,
    postal_code   TEXT,
    phone         TEXT,
    website       TEXT,
    rating        REAL,
    reviews       INTEGER,
    latitude      REAL,
    longitude     REAL,
    maps_url      TEXT,
    claimed       INTEGER,
    closed        INTEGER NOT NULL DEFAULT 0,
    data          TEXT,
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL
);
CREATE INDEX businesses_city ON businesses(city, neighborhood);

-- O negócio dentro de um projeto: etapa do funil, score, dono.
CREATE TABLE leads (
    id               INTEGER PRIMARY KEY,
    project_id       INTEGER NOT NULL REFERENCES projects(id),
    business_id      INTEGER NOT NULL REFERENCES businesses(id),
    stage            TEXT NOT NULL DEFAULT 'novo',
    score            INTEGER,
    tier             TEXT,
    owner            TEXT,
    search_position  INTEGER,
    tags             TEXT NOT NULL DEFAULT '[]',
    notes            TEXT,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL,
    deleted_at       INTEGER,
    UNIQUE (project_id, business_id)
);
CREATE INDEX leads_stage ON leads(project_id, stage);

-- E-mails, telefones, WhatsApp e redes, com origem e resultado da verificação.
CREATE TABLE contacts (
    id            INTEGER PRIMARY KEY,
    business_id   INTEGER NOT NULL REFERENCES businesses(id),
    kind          TEXT NOT NULL,
    value         TEXT NOT NULL,
    source        TEXT NOT NULL DEFAULT 'maps',
    verification  TEXT,
    verified_at   INTEGER,
    created_at    INTEGER NOT NULL,
    UNIQUE (business_id, kind, value)
);

-- Cada resposta do modelo de decisão, para auditar por que um lead subiu ou caiu.
CREATE TABLE decisions (
    id           INTEGER PRIMARY KEY,
    lead_id      INTEGER NOT NULL REFERENCES leads(id),
    question     TEXT NOT NULL,
    option       TEXT NOT NULL,
    probability  REAL NOT NULL,
    model        TEXT NOT NULL,
    created_at   INTEGER NOT NULL
);
CREATE INDEX decisions_lead ON decisions(lead_id, created_at);

-- Histórico do lead: mensagens, ligações, notas, mudanças de etapa.
CREATE TABLE activities (
    id          INTEGER PRIMARY KEY,
    lead_id     INTEGER NOT NULL REFERENCES leads(id),
    kind        TEXT NOT NULL,
    body        TEXT NOT NULL DEFAULT '',
    created_at  INTEGER NOT NULL
);
CREATE INDEX activities_lead ON activities(lead_id, created_at);

-- Agenda: ligações, reuniões, vídeos, com resultado.
CREATE TABLE events (
    id          INTEGER PRIMARY KEY,
    lead_id     INTEGER REFERENCES leads(id),
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    starts_at   INTEGER NOT NULL,
    ends_at     INTEGER NOT NULL,
    outcome     TEXT,
    notes       TEXT,
    created_at  INTEGER NOT NULL,
    deleted_at  INTEGER
);
CREATE INDEX events_time ON events(starts_at);

CREATE TABLE automations (
    id           INTEGER PRIMARY KEY,
    project_id   INTEGER REFERENCES projects(id),
    name         TEXT NOT NULL,
    rule         TEXT NOT NULL,
    schedule     TEXT,
    enabled      INTEGER NOT NULL DEFAULT 1,
    last_run_at  INTEGER,
    created_at   INTEGER NOT NULL
);

-- Modelos de mensagem com [variáveis].
CREATE TABLE templates (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    channel     TEXT NOT NULL DEFAULT 'whatsapp',
    body        TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

-- Metas do mês ("2026-12").
CREATE TABLE goals (
    month           TEXT PRIMARY KEY,
    leads_target    INTEGER,
    clients_target  INTEGER,
    average_ticket  REAL
);

-- Filtros salvos da Base de dados.
CREATE TABLE saved_views (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    filter      TEXT NOT NULL,
    created_at  INTEGER NOT NULL
);

-- Busca por texto sem acento ("padaria sao jose" acha "Padaria São José").
CREATE VIRTUAL TABLE leads_fts USING fts5(
    name, category, address, city,
    content = 'businesses', content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TRIGGER businesses_ai AFTER INSERT ON businesses BEGIN
    INSERT INTO leads_fts(rowid, name, category, address, city) VALUES (new.id, new.name, new.category, new.address, new.city);
END;
CREATE TRIGGER businesses_ad AFTER DELETE ON businesses BEGIN
    INSERT INTO leads_fts(leads_fts, rowid, name, category, address, city) VALUES ('delete', old.id, old.name, old.category, old.address, old.city);
END;
CREATE TRIGGER businesses_au AFTER UPDATE OF name, category, address, city ON businesses BEGIN
    INSERT INTO leads_fts(leads_fts, rowid, name, category, address, city) VALUES ('delete', old.id, old.name, old.category, old.address, old.city);
    INSERT INTO leads_fts(rowid, name, category, address, city) VALUES (new.id, new.name, new.category, new.address, new.city);
END;
