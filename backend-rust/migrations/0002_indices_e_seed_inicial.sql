CREATE INDEX ix_membros_church_ativo ON membros(church_id, ativo, nome_exibicao);
CREATE INDEX ix_lancamentos_church_competencia ON lancamentos_financeiros(church_id, competencia, fundo_id);
CREATE INDEX ix_escalas_church_culto ON escalas_itens(church_id, culto_id);
CREATE INDEX ix_chamadas_church_classe ON ebd_chamadas(church_id, classe_id, data_aula);
CREATE INDEX ix_sessoes_church_user ON sessoes(church_id, user_id);
CREATE INDEX ix_auditoria_church_alvo ON auditoria_acesso_dados(church_id, target_membro_id);

-- Seed da igreja padrão: somente dados fictícios.
INSERT INTO fundos (id, church_id, codigo, nome, compoe_base_missoes) VALUES
    ('01930000-0000-7000-8000-000000000003', '01930000-0000-7000-8000-000000000001', 'GERAL', 'Fundo Geral', 0),
    ('01930000-0000-7000-8000-000000000004', '01930000-0000-7000-8000-000000000001', 'MISSOES', 'Fundo de Missões', 1),
    ('01930000-0000-7000-8000-000000000005', '01930000-0000-7000-8000-000000000001', 'CONSTRUCAO', 'Fundo de Construção', 0);

INSERT INTO membros (id, church_id, nome_completo, nome_exibicao, email, perfil,
                     consentimento_lgpd_versao, consentimento_lgpd_em, created_at, updated_at)
VALUES ('01930000-0000-7000-8000-000000000002', '01930000-0000-7000-8000-000000000001',
        'Pessoa Exemplo 1', 'Exemplo 1', 'pessoa1@example.com', 'Admin',
        '1.0', '2026-12-14T00:00:00Z', '2026-12-14T00:00:00Z', '2026-12-14T00:00:00Z');
