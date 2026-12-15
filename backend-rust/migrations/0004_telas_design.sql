-- Telas do design (change `telas-design`). Aditiva: não altera as migrations anteriores.
CREATE TABLE familias (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome TEXT NOT NULL COLLATE NOCASE CHECK (length(nome) BETWEEN 2 AND 80),
    UNIQUE (church_id, nome)
) STRICT;

CREATE TABLE membros_extra (
    membro_id TEXT PRIMARY KEY REFERENCES membros(id),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    data_nascimento TEXT CHECK (data_nascimento IS NULL OR length(data_nascimento) = 10),
    familia_id TEXT REFERENCES familias(id),
    bloqueado_em TEXT CHECK (bloqueado_em IS NULL OR length(bloqueado_em) <= 32)
) STRICT;

CREATE TABLE comunicados (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    titulo TEXT NOT NULL CHECK (length(titulo) BETWEEN 3 AND 120),
    conteudo TEXT NOT NULL CHECK (length(conteudo) BETWEEN 1 AND 5000),
    imagem_key TEXT CHECK (imagem_key IS NULL OR length(imagem_key) <= 255),
    estado TEXT NOT NULL CHECK (estado IN ('RASCUNHO', 'PUBLICADO', 'RETIRADO')),
    publica_em TEXT CHECK (publica_em IS NULL OR length(publica_em) <= 32),
    expira_em TEXT CHECK (expira_em IS NULL OR length(expira_em) <= 32),
    autor_id TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE eventos (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    titulo TEXT NOT NULL CHECK (length(titulo) BETWEEN 3 AND 120),
    descricao TEXT CHECK (descricao IS NULL OR length(descricao) <= 2000),
    inicio TEXT NOT NULL CHECK (length(inicio) <= 32),
    fim TEXT NOT NULL CHECK (length(fim) <= 32),
    local TEXT CHECK (local IS NULL OR length(local) <= 120),
    responsavel TEXT CHECK (responsavel IS NULL OR length(responsavel) <= 120),
    estado TEXT NOT NULL CHECK (estado IN ('RASCUNHO', 'PUBLICADO', 'CANCELADO')),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE inscricoes (
    evento_id TEXT NOT NULL REFERENCES eventos(id),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    PRIMARY KEY (evento_id, membro_id)
) STRICT;

CREATE TABLE auditoria_acoes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    actor_user_id TEXT NOT NULL REFERENCES membros(id),
    acao TEXT NOT NULL CHECK (length(acao) BETWEEN 3 AND 60),
    entidade TEXT NOT NULL CHECK (length(entidade) BETWEEN 2 AND 40),
    entidade_id TEXT NOT NULL CHECK (length(entidade_id) <= 36),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE configuracoes (
    church_id TEXT PRIMARY KEY CHECK (length(church_id) = 36),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 120),
    endereco TEXT CHECK (endereco IS NULL OR length(endereco) <= 200)
) STRICT;

CREATE INDEX ix_membros_extra_familia ON membros_extra(church_id, familia_id);
CREATE INDEX ix_comunicados_church ON comunicados(church_id, estado, publica_em);
CREATE INDEX ix_eventos_church ON eventos(church_id, estado, inicio);
CREATE INDEX ix_inscricoes_membro ON inscricoes(church_id, membro_id);
CREATE INDEX ix_auditoria_acoes_church ON auditoria_acoes(church_id, created_at);
