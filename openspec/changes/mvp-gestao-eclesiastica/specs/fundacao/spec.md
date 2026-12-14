# Delta Spec: fundacao

## ADDED Requirements

### Requirement: Ambiente local em containers
The system SHALL subir `sqld`, aplicação e banco migrado somente com `docker compose up -d --build`, com portas de host configuráveis.

#### Scenario: Stack saudável
- **WHEN** o desenvolvedor executa `docker compose up -d --build`
- **THEN** `GET /api/health` responde 200 na porta configurada e a SPA é servida na mesma origem

#### Scenario: Porta 8080 ocupada
- **WHEN** `SQLD_HOST_PORT=18080` é definido
- **THEN** o `sqld` publica a porta 18080 e a aplicação continua conectada por `sqld:8080`

#### Scenario: Banco indisponível
- **WHEN** a aplicação recebe uma requisição de dados e o `sqld` está fora do ar
- **THEN** a resposta é 503 `ERR_BANCO_INDISPONIVEL` sem detalhes internos

### Requirement: Migrations versionadas
The system SHALL aplicar cada migration pendente uma única vez, em ordem, de forma atômica, registrando em `_schema_migrations`.

#### Scenario: Banco vazio
- **WHEN** o runner executa em banco vazio
- **THEN** `0001`, `0002` e `0003` são aplicadas e registradas

#### Scenario: Reexecução
- **WHEN** o runner executa novamente
- **THEN** nenhuma migration é reaplicada e o código de saída é 0

#### Scenario: Migration com erro
- **WHEN** um statement de uma migration falha
- **THEN** a migration não é registrada, nenhuma alteração parcial permanece e o código de saída é 1

#### Scenario: Restrição de integridade
- **WHEN** uma escrita viola `STRICT`, `CHECK`, `UNIQUE` ou chave estrangeira
- **THEN** o banco rejeita a escrita e a API responde código semântico sem efeitos colaterais

### Requirement: Transações em lote
The system SHALL executar escritas relacionadas em uma única transação atômica.

#### Scenario: Sucesso
- **WHEN** todos os statements de uma transação são válidos
- **THEN** todos são confirmados juntos

#### Scenario: Falha no meio da transação
- **WHEN** o segundo statement de uma transação falha
- **THEN** o primeiro statement é revertido

### Requirement: Erros semânticos
The system SHALL responder erros como `{code, params, trace_id}` sem texto humano, e o frontend SHALL traduzir cada código.

#### Scenario: Erro de validação
- **WHEN** um formulário é enviado com campo inválido
- **THEN** a API responde 422 com `fields` e a UI mostra a mensagem em PT-BR ligada ao campo

#### Scenario: Código sem tradução
- **WHEN** a UI recebe um código desconhecido
- **THEN** exibe mensagem genérica traduzida com o `trace_id`

#### Scenario: Payload grande
- **WHEN** uma requisição de API excede 64 KB
- **THEN** a resposta é 413 `ERR_PAYLOAD_GRANDE` e nada é processado

### Requirement: Idempotência de mutações
The system SHALL processar uma mutação com o mesmo `Idempotency-Key` no máximo uma vez.

#### Scenario: Repetição
- **WHEN** a mesma requisição é reenviada com a mesma chave
- **THEN** a resposta original é devolvida sem nova escrita

#### Scenario: Chave reutilizada com corpo diferente
- **WHEN** a chave é reenviada com outro corpo
- **THEN** a resposta é 422 `ERR_IDEMPOTENCY_KEY_REUSADA`

#### Scenario: Requisições concorrentes
- **WHEN** duas requisições com a mesma chave chegam ao mesmo tempo
- **THEN** somente uma executa e a outra recebe a resposta salva ou 409 `ERR_IDEMPOTENCY_EM_ANDAMENTO`

#### Scenario: Chave obrigatória ausente
- **WHEN** uma rota que exige a chave é chamada sem ela ou com formato inválido
- **THEN** a resposta é 422 `ERR_IDEMPOTENCY_KEY_INVALIDA`

### Requirement: Acessibilidade WCAG 2.2 AA
The system SHALL ser operável por teclado e leitor de tela, com contraste mínimo 4.5:1 e alvos de 44x44 px.

#### Scenario: Skip link e foco de rota
- **WHEN** o usuário navega para outra página
- **THEN** o foco vai para o `<h1>`, `document.title` é traduzido e o skip link é o primeiro elemento focável

#### Scenario: Modal ou drawer
- **WHEN** o usuário abre um modal e pressiona `Esc`
- **THEN** o modal fecha e o foco volta ao acionador; enquanto aberto, o foco não sai do modal

#### Scenario: Formulário inválido
- **WHEN** o usuário submete formulário inválido
- **THEN** o foco vai ao primeiro campo inválido, com `aria-invalid`, `aria-describedby` e anúncio assertivo

#### Scenario: Movimento reduzido e alto contraste
- **WHEN** o sistema operacional pede movimento reduzido ou o usuário ativa Alto Contraste
- **THEN** animações são removidas ou o tema de alto contraste é aplicado e persistido

#### Scenario: Auditoria automatizada
- **WHEN** o E2E executa `axe-core` em cada tela
- **THEN** há zero violações WCAG 2.2 AA

### Requirement: Observabilidade sem PII
The system SHALL emitir logs JSON contendo somente IDs, códigos, rota padrão, status e duração.

#### Scenario: Requisição com dados pessoais
- **WHEN** uma requisição com nome, CPF, e-mail ou telefone é processada ou falha
- **THEN** nenhum desses valores aparece no stdout

### Requirement: Cabeçalhos de segurança e isolamento por igreja
The system SHALL enviar CSP restritiva e filtrar todo acesso a dados por `church_id` do contexto do servidor.

#### Scenario: Cabeçalhos
- **WHEN** a SPA ou a API responde
- **THEN** há CSP sem `unsafe-eval`, `nosniff` e proteção contra framing

#### Scenario: Registro de outra igreja
- **WHEN** o usuário requisita o id de um registro de outro `church_id`
- **THEN** a resposta é 404

#### Scenario: Origem estranha
- **WHEN** uma mutação chega com header `Origin` diferente da aplicação
- **THEN** a resposta é 403 sem efeito

### Requirement: Fase 7 isolada
The system SHALL manter Auth0, R2 e SMTP atrás de ports e da feature `prod-cloud` desligada.

#### Scenario: Funcionalidade desabilitada
- **WHEN** um endpoint de convite é chamado sem `prod-cloud`
- **THEN** a resposta é 501 `ERR_FUNCIONALIDADE_DESABILITADA`
