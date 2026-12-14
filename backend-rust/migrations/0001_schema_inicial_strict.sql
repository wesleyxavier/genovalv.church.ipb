CREATE TABLE _schema_migrations (
    version TEXT PRIMARY KEY CHECK (length(version) <= 64),
    applied_at TEXT NOT NULL CHECK (length(applied_at) <= 32)
) STRICT;

CREATE TABLE idempotency_keys (
    idempotency_key TEXT PRIMARY KEY CHECK (length(idempotency_key) = 36),
    user_id TEXT NOT NULL CHECK (length(user_id) = 36),
    request_hash TEXT NOT NULL CHECK (length(request_hash) = 64),
    status_code INT NOT NULL CHECK (status_code BETWEEN 100 AND 599),
    response_body TEXT NOT NULL CHECK (length(response_body) <= 65536),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32)
) STRICT;

CREATE TABLE membros (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome_completo TEXT NOT NULL CHECK (length(nome_completo) BETWEEN 3 AND 120),
    nome_exibicao TEXT NOT NULL CHECK (length(nome_exibicao) BETWEEN 2 AND 60),
    cpf TEXT CHECK (cpf IS NULL OR length(cpf) = 11),
    telefone TEXT CHECK (telefone IS NULL OR length(telefone) <= 20),
    email TEXT CHECK (email IS NULL OR length(email) <= 120),
    auth0_sub TEXT CHECK (auth0_sub IS NULL OR length(auth0_sub) <= 128),
    perfil TEXT NOT NULL CHECK (perfil IN ('Admin', 'Secretaria', 'Tesouraria', 'ProfessorEBD', 'LiderCelula', 'LiderMinisterio', 'Membro')),
    data_batismo TEXT CHECK (data_batismo IS NULL OR length(data_batismo) = 10),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    consentimento_lgpd_versao TEXT NOT NULL CHECK (length(consentimento_lgpd_versao) <= 16),
    consentimento_lgpd_em TEXT NOT NULL CHECK (length(consentimento_lgpd_em) <= 32),
    retencao_ate TEXT CHECK (retencao_ate IS NULL OR length(retencao_ate) <= 32),
    anonimizado_em TEXT CHECK (anonimizado_em IS NULL OR length(anonimizado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE convites_acesso (
    token_hash TEXT PRIMARY KEY CHECK (length(token_hash) = 64),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    email_destino TEXT NOT NULL CHECK (length(email_destino) <= 120),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32),
    usado_em TEXT CHECK (usado_em IS NULL OR length(usado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE sessoes (
    id TEXT PRIMARY KEY CHECK (length(id) = 64),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    user_id TEXT NOT NULL REFERENCES membros(id),
    indexeddb_key_b64 TEXT NOT NULL CHECK (length(indexeddb_key_b64) BETWEEN 32 AND 64),
    device_expires_at TEXT NOT NULL CHECK (length(device_expires_at) <= 32),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE auditoria_acesso_dados (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    actor_user_id TEXT NOT NULL REFERENCES membros(id),
    target_membro_id TEXT NOT NULL REFERENCES membros(id),
    campos_acessados TEXT NOT NULL CHECK (length(campos_acessados) <= 120),
    trace_id TEXT NOT NULL CHECK (length(trace_id) <= 64),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

-- Módulo EBD
CREATE TABLE ebd_classes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    faixa_etaria TEXT CHECK (faixa_etaria IS NULL OR length(faixa_etaria) <= 40),
    professor_id TEXT NOT NULL REFERENCES membros(id),
    ativa INT NOT NULL DEFAULT 1 CHECK (ativa IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE ebd_matriculas (
    classe_id TEXT NOT NULL REFERENCES ebd_classes(id),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    PRIMARY KEY (classe_id, membro_id)
) STRICT;

CREATE TABLE ebd_chamadas (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    classe_id TEXT NOT NULL REFERENCES ebd_classes(id),
    data_aula TEXT NOT NULL CHECK (length(data_aula) = 10), -- YYYY-MM-DD (America/Sao_Paulo)
    visitantes_qtd INT NOT NULL DEFAULT 0 CHECK (visitantes_qtd >= 0),
    biblias_qtd INT NOT NULL DEFAULT 0 CHECK (biblias_qtd >= 0),
    revistas_qtd INT NOT NULL DEFAULT 0 CHECK (revistas_qtd >= 0),
    oferta_centavos INT NOT NULL DEFAULT 0 CHECK (oferta_centavos >= 0),
    registrado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    UNIQUE (classe_id, data_aula)
) STRICT;

CREATE TABLE ebd_presencas (
    chamada_id TEXT NOT NULL REFERENCES ebd_chamadas(id),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    presente INT NOT NULL CHECK (presente IN (0, 1)),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    PRIMARY KEY (chamada_id, membro_id)
) STRICT;

-- Módulo Células
CREATE TABLE celulas (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    lider_id TEXT NOT NULL REFERENCES membros(id),
    anfitriao_nome TEXT NOT NULL CHECK (length(anfitriao_nome) BETWEEN 2 AND 100),
    dia_semana INT NOT NULL CHECK (dia_semana BETWEEN 0 AND 6),
    horario TEXT NOT NULL CHECK (length(horario) = 5), -- HH:MM
    ativa INT NOT NULL DEFAULT 1 CHECK (ativa IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE celula_reunioes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    celula_id TEXT NOT NULL REFERENCES celulas(id),
    data_reuniao TEXT NOT NULL CHECK (length(data_reuniao) = 10),
    presentes_qtd INT NOT NULL CHECK (presentes_qtd >= 0),
    visitantes_qtd INT NOT NULL DEFAULT 0 CHECK (visitantes_qtd >= 0),
    oferta_centavos INT NOT NULL DEFAULT 0 CHECK (oferta_centavos >= 0),
    pedidos_oracao TEXT CHECK (pedidos_oracao IS NULL OR length(pedidos_oracao) <= 1000),
    registrado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    UNIQUE (celula_id, data_reuniao)
) STRICT;

-- Módulo Escalas de Culto
CREATE TABLE cultos (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    titulo TEXT NOT NULL CHECK (length(titulo) BETWEEN 3 AND 80),
    data_culto TEXT NOT NULL CHECK (length(data_culto) = 10),
    horario_inicio TEXT NOT NULL CHECK (length(horario_inicio) = 5),
    horario_fim TEXT NOT NULL CHECK (length(horario_fim) = 5),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE escalas_itens (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    culto_id TEXT NOT NULL REFERENCES cultos(id),
    ministerio TEXT NOT NULL CHECK (length(ministerio) BETWEEN 2 AND 50),
    funcao TEXT NOT NULL CHECK (length(funcao) BETWEEN 2 AND 50),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    confirmado INT NOT NULL DEFAULT 0 CHECK (confirmado IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    UNIQUE (culto_id, membro_id)
) STRICT;

-- Módulo Financeiro & Missões
CREATE TABLE fundos (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    codigo TEXT NOT NULL CHECK (length(codigo) BETWEEN 2 AND 30),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    compoe_base_missoes INT NOT NULL DEFAULT 0 CHECK (compoe_base_missoes IN (0, 1)),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    UNIQUE (church_id, codigo)
) STRICT;

CREATE TABLE compromissos_missionarios (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    missionario_nome TEXT NOT NULL CHECK (length(missionario_nome) BETWEEN 3 AND 100),
    campo_missionario TEXT NOT NULL CHECK (length(campo_missionario) BETWEEN 2 AND 100),
    valor_mensal_centavos INT NOT NULL CHECK (valor_mensal_centavos > 0),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE fechamentos_mensais (
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    competencia TEXT NOT NULL CHECK (length(competencia) = 7), -- YYYY-MM
    total_entradas_centavos INT NOT NULL,
    total_saidas_centavos INT NOT NULL,
    repasse_missoes_total_centavos INT NOT NULL,
    complemento_caixa_missoes_centavos INT NOT NULL,
    fechado_por TEXT NOT NULL REFERENCES membros(id),
    fechado_em TEXT NOT NULL CHECK (length(fechado_em) <= 32),
    PRIMARY KEY (church_id, competencia)
) STRICT;

CREATE TABLE lancamentos_financeiros (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    fundo_id TEXT NOT NULL REFERENCES fundos(id),
    competencia TEXT NOT NULL CHECK (length(competencia) = 7),
    tipo TEXT NOT NULL CHECK (tipo IN ('ENTRADA', 'SAIDA', 'ESTORNO')),
    categoria TEXT NOT NULL CHECK (length(categoria) BETWEEN 2 AND 60),
    valor_centavos INT NOT NULL CHECK (valor_centavos > 0),
    descricao TEXT NOT NULL CHECK (length(descricao) BETWEEN 3 AND 250),
    membro_id TEXT REFERENCES membros(id),
    lancamento_estornado_id TEXT REFERENCES lancamentos_financeiros(id),
    comprovante_key TEXT CHECK (comprovante_key IS NULL OR length(comprovante_key) <= 255),
    comprovante_sha256 TEXT CHECK (comprovante_sha256 IS NULL OR length(comprovante_sha256) = 64),
    criado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE ofertas_ebd_pendentes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    chamada_id TEXT NOT NULL UNIQUE REFERENCES ebd_chamadas(id),
    valor_centavos INT NOT NULL CHECK (valor_centavos > 0),
    status TEXT NOT NULL CHECK (status IN ('PENDENTE', 'CONFIRMADA')),
    lancamento_id TEXT REFERENCES lancamentos_financeiros(id),
    confirmado_por TEXT REFERENCES membros(id),
    confirmado_em TEXT CHECK (confirmado_em IS NULL OR length(confirmado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;
