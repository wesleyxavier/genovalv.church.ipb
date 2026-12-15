# Delta Spec: auth-rbac

## ADDED Requirements

### Requirement: Autenticação de desenvolvimento
The system SHALL autenticar por `dev-auth` somente quando a feature está compilada e `APP_ENV=dev`.

#### Scenario: Perfil por variável de ambiente
- **WHEN** uma requisição sem headers dev chega em `APP_ENV=dev`
- **THEN** o contexto usa `DEV_AUTH_USER_ID` e `DEV_AUTH_PROFILE`

#### Scenario: Troca de perfil por header
- **WHEN** a requisição envia `X-Dev-User-Id` ou `X-Dev-Profile`
- **THEN** o contexto usa o usuário e o perfil informados

#### Scenario: Ambiente errado
- **WHEN** um build com `dev-auth` roda com `APP_ENV` diferente de `dev`
- **THEN** toda requisição responde 500 sem executar handlers

#### Scenario: Usuário inválido ou inativo
- **WHEN** o usuário informado não existe, está inativo ou o perfil é inválido
- **THEN** a resposta é 401 `ERR_NAO_AUTENTICADO`

#### Scenario: Build sem dev-auth
- **WHEN** o build não tem `dev-auth` e a requisição envia headers `X-Dev-*`
- **THEN** os headers são ignorados e, sem cookie válido, a resposta é 401

### Requirement: Sessão e chave offline
The system SHALL manter sessão deslizante de 30 minutos, limitada a 7 dias por aparelho, com chave aleatória de 256 bits para o IndexedDB.

#### Scenario: Consulta da sessão
- **WHEN** o frontend chama `GET /api/auth/me`
- **THEN** recebe usuário, perfil, permissões e `indexeddb_key_b64`, importada como chave não exportável somente em memória

#### Scenario: Renovação silenciosa
- **WHEN** uma sessão válida é usada
- **THEN** a expiração é estendida sem ultrapassar o limite do aparelho e a chave não muda

#### Scenario: Sessão expirada
- **WHEN** o cookie aponta para sessão expirada
- **THEN** a resposta é 401 e a UI pede novo acesso sem apagar a Outbox

#### Scenario: Novo acesso no mesmo aparelho
- **WHEN** o usuário entra novamente antes do limite do aparelho
- **THEN** a chave anterior é preservada e sessões expiradas são removidas na mesma transação

#### Scenario: Logout
- **WHEN** o usuário sai sem pendências
- **THEN** a sessão é apagada, o cookie expira e a chave e o cache local são destruídos

#### Scenario: Logout com Outbox pendente
- **WHEN** há itens na Outbox e a sincronização falha ou o aparelho está offline
- **THEN** o logout é bloqueado com aviso anunciado ao leitor de tela

#### Scenario: F5 offline
- **WHEN** a página é recarregada sem rede
- **THEN** os dados locais ficam bloqueados e uma tela pede reconexão

### Requirement: Matriz de permissões
The system SHALL aplicar no backend a matriz RBAC do PRD §5, com escopo Global, Sua Turma, Sua Célula, Sua Equipe, Seu Ministério ou Próprio.

#### Scenario: Ação permitida
- **WHEN** um perfil chama ação permitida dentro do seu escopo
- **THEN** a ação é executada e o resultado é limitado ao escopo

#### Scenario: Ação negada
- **WHEN** um perfil chama ação marcada como Negado
- **THEN** a resposta é 403 `ERR_ACESSO_NEGADO` sem efeito

#### Scenario: Fora do escopo
- **WHEN** um perfil com escopo restrito acessa registro fora do seu vínculo
- **THEN** a resposta é 404 e listas não incluem o registro

#### Scenario: Vínculo inexistente
- **WHEN** um líder ou professor não tem célula, ministério ou turma
- **THEN** a lista vem vazia, sem erro

#### Scenario: Menu por perfil
- **WHEN** um usuário entra
- **THEN** o menu mostra somente módulos permitidos e a rota direta proibida mostra tela de acesso negado

### Requirement: Convite de primeiro acesso
The system SHALL modelar convite com token de 32 bytes, armazenado somente como SHA-256, válido por 24 horas e de uso único.

#### Scenario: Convite válido
- **WHEN** o use case de aceite recebe token válido e não usado
- **THEN** o convite é marcado como usado

#### Scenario: Convite expirado, usado ou desconhecido
- **WHEN** o token não é mais válido
- **THEN** o use case retorna `ERR_CONVITE_INVALIDO` sem distinguir o motivo
