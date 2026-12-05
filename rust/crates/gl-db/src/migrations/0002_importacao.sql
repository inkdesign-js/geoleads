-- Projetos trazidos do app anterior (WPF): o id antigo evita importar duas vezes.
ALTER TABLE projects ADD COLUMN legacy_id TEXT;
CREATE UNIQUE INDEX projects_legacy ON projects(legacy_id) WHERE legacy_id IS NOT NULL;
