ALTER TABLE membros ADD COLUMN vinculo TEXT NOT NULL DEFAULT 'MEMBRO' CHECK (vinculo IN ('MEMBRO','CONGREGADO','VISITANTE'));
CREATE UNIQUE INDEX ux_membros_church_cpf ON membros(church_id, cpf) WHERE cpf IS NOT NULL;

CREATE TABLE celula_membros (
  celula_id TEXT NOT NULL REFERENCES celulas(id), membro_id TEXT NOT NULL REFERENCES membros(id),
  church_id TEXT NOT NULL CHECK (length(church_id) = 36), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (celula_id, membro_id)) STRICT;
CREATE TABLE ministerio_lideres (
  church_id TEXT NOT NULL CHECK (length(church_id) = 36),
  ministerio TEXT NOT NULL COLLATE NOCASE CHECK (length(ministerio) BETWEEN 2 AND 50),
  membro_id TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, ministerio, membro_id)) STRICT;
CREATE TABLE ministerio_membros (
  church_id TEXT NOT NULL CHECK (length(church_id) = 36),
  ministerio TEXT NOT NULL COLLATE NOCASE CHECK (length(ministerio) BETWEEN 2 AND 50),
  membro_id TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, ministerio, membro_id)) STRICT;
CREATE TABLE ebd_chamada_campos (
  chamada_id TEXT NOT NULL REFERENCES ebd_chamadas(id),
  campo TEXT NOT NULL CHECK (campo IN ('visitantes_qtd','biblias_qtd','revistas_qtd','oferta_centavos')),
  updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32), PRIMARY KEY (chamada_id, campo)) STRICT;
CREATE TABLE importacao_lotes (
  import_id TEXT NOT NULL CHECK (length(import_id) = 36), lote_seq INT NOT NULL CHECK (lote_seq >= 1),
  church_id TEXT NOT NULL CHECK (length(church_id) = 36), tipo TEXT NOT NULL CHECK (tipo IN ('MEMBROS','SALDOS')),
  request_hash TEXT NOT NULL CHECK (length(request_hash) = 64),
  inseridos INT NOT NULL CHECK (inseridos >= 0), ignorados INT NOT NULL CHECK (ignorados >= 0),
  criado_por TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, import_id, lote_seq)) STRICT;

CREATE INDEX ix_celula_membros ON celula_membros(church_id, membro_id);
CREATE INDEX ix_ministerio_membros ON ministerio_membros(church_id, membro_id);
CREATE UNIQUE INDEX ux_lancamento_estorno ON lancamentos_financeiros(lancamento_estornado_id) WHERE lancamento_estornado_id IS NOT NULL;

CREATE TRIGGER trg_lancamento_sem_update BEFORE UPDATE ON lancamentos_financeiros
BEGIN SELECT RAISE(ABORT, 'ERR_LANCAMENTO_IMUTAVEL'); END;
CREATE TRIGGER trg_lancamento_sem_delete BEFORE DELETE ON lancamentos_financeiros
BEGIN SELECT RAISE(ABORT, 'ERR_LANCAMENTO_IMUTAVEL'); END;
CREATE TRIGGER trg_lancamento_mes_fechado BEFORE INSERT ON lancamentos_financeiros
WHEN EXISTS (SELECT 1 FROM fechamentos_mensais f WHERE f.church_id = NEW.church_id AND f.competencia = NEW.competencia)
BEGIN SELECT RAISE(ABORT, 'ERR_COMPETENCIA_FECHADA'); END;
