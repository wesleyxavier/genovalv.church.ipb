# PRD — Genova Church
## Sistema de Gestão e Relacionamento da Igreja

**Versão:** 1.0 — Proposta de MVP  
**Data:** 13/12/2026  
**Público inicial:** IPB Jardim Alvorada  
**Status:** Proposta para validação  
**Plataforma:** Aplicação web responsiva e PWA

---

# 1. Visão do produto

## 1.1. Objetivo

Desenvolver uma plataforma digital para centralizar informações, atividades e processos administrativos da igreja, facilitando a comunicação entre membros, liderança e equipes ministeriais.

O Genova Church deve oferecer uma experiência simples para os membros e ferramentas específicas para os responsáveis por cada área.

O produto será desenvolvido em módulos, permitindo adicionar funcionalidades gradualmente sem exigir a reconstrução da plataforma.

## 1.2. Problemas que pretende resolver

- Cadastro de membros mantido em planilhas.
- Informações dispersas em conversas e documentos.
- Dificuldade de comunicar avisos à igreja.
- Falta de centralização da agenda.
- Controle manual de presença na EBD e nas células.
- Falta de organização dos processos administrativos.
- Ausência de controle unificado de usuários e permissões.
- Dificuldade de consultar informações atualizadas.

## 1.3. Princípios do produto

1. Simplicidade: cada tela deve apresentar apenas o necessário para realizar uma tarefa.
2. Acessibilidade: funcionar bem em computadores, tablets e celulares.
3. Segurança: cada usuário acessa somente as informações autorizadas.
4. Modularidade: cada área possui suas próprias funcionalidades.
5. Evolução gradual: funcionalidades futuras não devem complicar o MVP.
6. Consistência: mesma identidade visual e padrões de navegação.
7. Rastreabilidade: alterações administrativas importantes devem ser registradas.

---

# 2. Público e atores

| Ator | Responsabilidade |
|---|---|
| Administrador | Configuração geral e gestão de acessos |
| Secretaria | Cadastro e manutenção dos membros |
| Pastor | Acompanhamento e atividades pastorais autorizadas |
| Membro | Consulta de informações e atualização dos próprios dados |
| Professor | Gestão de classes e frequência da EBD |
| Tesoureiro | Gestão financeira |
| Líder de célula | Gestão do grupo e presença |
| Coordenador de ministério | Organização de equipes e escalas |
| Visitante | Participação em atividades públicas, sem conta obrigatória |

Os atores são funções de negócio, não necessariamente contas diferentes. Uma pessoa poderá exercer mais de uma função.

---

# 3. Escopo do produto

## 3.1. MVP — primeira versão

O MVP terá cinco entregas principais:

1. Autenticação e primeiro acesso.
2. Gestão de membros e importação CSV.
3. Portal inicial do membro.
4. Comunicados e avisos.
5. Agenda e eventos básicos.

Também inclui infraestrutura de permissões, auditoria e administração necessária para operar com segurança.

### Fora do MVP

- Gestão financeira.
- Gestão completa da EBD.
- Gestão de células.
- Gestão pastoral.
- Controle de patrimônio.
- Gestão de diaconia.
- Escalas de louvor e mídia.
- Aplicativo nativo Android/iOS.
- Integração bancária e PIX.
- Notificações push avançadas.
- Multi-igreja.

Esses módulos ficam previstos na arquitetura e no planejamento, mas não serão implementados na primeira entrega.

## 3.2. Critério de conclusão do MVP

O MVP será considerado funcional quando:

- A secretaria conseguir importar os cadastros existentes.
- Os membros com e-mail válido conseguirem ativar suas contas.
- O administrador conseguir controlar os acessos.
- Os membros conseguirem consultar seus dados.
- A secretaria conseguir publicar comunicados.
- Os membros conseguirem consultar a agenda.
- Os usuários não conseguirem acessar informações não autorizadas.
- Os principais fluxos estiverem cobertos por testes automatizados.

---

# 4. Identidade visual e experiência

## 4.1. Direção visual

A identidade deve transmitir confiança, acolhimento, organização e simplicidade.

Referência: identidade visual do ambiente do Coral Jardim Alvorada e paleta já definida para o Genova Church.

### Paleta inicial

| Token | Cor | Aplicação |
|---|---|---|
| Brand | #0D4B3B | Marca e elementos institucionais |
| Green | #103F35 | Navegação e ações principais |
| Accent | #247A67 | Links e destaques |
| Accent Soft | #E7F2EB | Seleções e fundos |
| Gold | #C99524 | Destaques e detalhes |
| Gold Soft | #FFF4D8 | Alertas positivos e destaques |
| Cream | #F5F5EF | Fundo principal |
| Surface | #FFFFFF | Cards e formulários |
| Ink | #17352D | Texto principal |
| Muted | #52645B | Texto secundário |
| Line | #DAE3DA | Bordas |

O sistema deverá oferecer:
- Tema claro.
- Tema escuro.
- Tema automático.
- Menu lateral no desktop.
- Navegação inferior no celular.
- Componentes padronizados.
- Estados de carregamento, vazio, sucesso e erro.

## 4.2. Regras de experiência

- Evitar excesso de informações no painel inicial.
- Utilizar linguagem simples e familiar.
- Não exibir gráficos administrativos sem necessidade.
- Priorizar listas e formulários objetivos.
- Evitar telas com muitas ações simultâneas.
- Utilizar confirmação em operações destrutivas ou sensíveis.
- Manter filtros e pesquisas consistentes entre módulos.

---

# 5. Módulo de autenticação e usuários

**Prioridade: MVP**

## 5.1. Objetivo

Permitir que membros e responsáveis acessem a plataforma de maneira segura, com uma única conta e permissões definidas.

## 5.2. Cadastro inicial

A secretaria importará os membros por arquivo CSV.

O sistema não criará automaticamente uma conta ativa para cada pessoa.

O cadastro do membro e a conta de autenticação serão entidades separadas.

### Entidade Membro

- ID.
- Nome completo.
- E-mail.
- Telefone.
- Data de nascimento.
- CPF, opcional e com acesso restrito, se houver necessidade legítima.
- Situação eclesiástica.
- Situação cadastral.
- Família.
- Data de entrada.
- Observações administrativas restritas.

### Entidade Usuário

- ID.
- Identificador de autenticação.
- E-mail de acesso.
- Membro associado.
- Estado da conta.
- Data de ativação.
- Último acesso.

Estados possíveis:
- Convite pendente.
- Ativo.
- Bloqueado.
- Desativado.

## 5.3. Fluxo de primeiro acesso

1. Secretaria importa os membros.
2. Sistema identifica registros com e-mail válido.
3. Administrador ou secretaria autorizada envia convite.
4. Membro recebe um link individual de ativação.
5. Membro cria sua própria senha.
6. Sistema ativa a conta.
7. Membro acessa o portal.

O CPF não será utilizado como senha.

O link de ativação deverá possuir validade, uso individual e proteção contra reutilização.

Membros sem e-mail poderão permanecer cadastrados normalmente, mas não terão acesso ao portal até que seja disponibilizado um e-mail válido.

## 5.4. Funcionalidades

- Login por e-mail e senha.
- Ativação de conta por convite.
- Recuperação de senha.
- Alteração de senha.
- Encerramento de sessão.
- Bloqueio e reativação de conta.
- Reenvio de convite.
- Consulta do estado da conta.
- Revogação de sessões pelo administrador.

## 5.5. Critérios de aceite

**UC-AUTH-01 — Ativar conta**

Dado um membro cadastrado com e-mail válido e sem conta ativa, quando recebe e utiliza um convite válido, então consegue definir sua senha e acessar o sistema.

**UC-AUTH-02 — Convite expirado**

Dado um convite expirado, quando o membro tenta utilizá-lo, então o sistema bloqueia a ativação e orienta solicitar novo convite.

**UC-AUTH-03 — Recuperar senha**

Dado um usuário ativo, quando solicita recuperação, então recebe um procedimento seguro de redefinição.

**UC-AUTH-04 — Conta bloqueada**

Dado um usuário bloqueado, quando tenta entrar, então o acesso é negado.

---

# 6. Módulo Members — Secretaria e membros

**Prioridade: MVP**

## 6.1. Objetivo

Substituir a planilha atual e estabelecer uma fonte única e confiável de cadastro de pessoas.

## 6.2. Funcionalidades

### Cadastro

- Criar membro.
- Editar dados.
- Consultar cadastro.
- Desativar cadastro.
- Reativar cadastro.
- Consultar histórico básico.

### Listagem

- Pesquisa por nome, e-mail ou telefone.
- Filtro por situação.
- Filtro por ativos e inativos.
- Ordenação alfabética.
- Paginação.
- Consulta de aniversariantes.

### Família

- Identificação de grupo familiar.
- Associação entre membros.
- Consulta dos integrantes da família.

### Importação CSV

Fluxo:

1. Selecionar arquivo.
2. Validar cabeçalhos.
3. Identificar registros válidos.
4. Identificar duplicidades.
5. Apresentar prévia.
6. Confirmar importação.
7. Apresentar relatório final.

Regras:
- Nome completo obrigatório.
- E-mail opcional no cadastro.
- E-mail deve ser único quando informado.
- CPF não será obrigatório.
- Não importar duplicidades silenciosamente.
- Não criar contas de usuário automaticamente.
- Permitir importar registros sem e-mail.
- Não gravar dados antes da confirmação.

### Exportação

- Exportação CSV de nome e e-mail, restrita a usuários autorizados.
- Não incluir CPF ou dados confidenciais na exportação padrão.

## 6.3. Critérios de aceite

**UC-MEM-01 — Importar membros**

Dado um CSV com registros válidos, inválidos e duplicados, quando a secretaria confirmar a importação, então apenas os registros válidos e não duplicados serão cadastrados.

**UC-MEM-02 — Pesquisar membro**

Dado um cadastro chamado João, quando a secretaria pesquisar por joao, então o sistema deverá apresentar o cadastro.

**UC-MEM-03 — Desativar membro**

Dado um membro ativo, quando a secretaria o desativar, então ele deixa de aparecer na listagem padrão, mas seu histórico permanece.

**UC-MEM-04 — Atualizar dados pessoais**

Dado um membro autenticado, quando acessar seu perfil, então poderá atualizar somente os campos autorizados para autoatendimento.

---

# 7. Portal do membro

**Prioridade: MVP**

## 7.1. Objetivo

Disponibilizar um ambiente simples para que cada membro encontre as informações mais importantes da igreja.

## 7.2. Painel inicial

Elementos:
- Saudação com primeiro nome.
- Próximos eventos.
- Comunicados recentes.
- Atalho para meu perfil.
- Atalho para agenda.
- Avisos importantes.

Não haverá indicadores administrativos, financeiros ou estatísticos nesse painel.

## 7.3. Perfil

- Consultar dados pessoais.
- Consultar e editar dados permitidos.
- Consultar informações familiares autorizadas.
- Alterar senha.
- Consultar estado da conta.

O membro não poderá alterar sua situação eclesiástica, data de entrada ou outros dados administrativos.

## 7.4. Critérios de aceite

**UC-PORTAL-01 — Consultar painel**

Dado um membro autenticado, quando acessar o portal, então visualizará os comunicados e eventos publicados para seu público.

**UC-PORTAL-02 — Consultar perfil**

Dado um membro autenticado, quando abrir seu perfil, então visualizará somente seus próprios dados e informações familiares autorizadas.

---

# 8. Módulo Notices — Comunicados

**Prioridade: MVP**

## 8.1. Objetivo

Centralizar os avisos oficiais da igreja.

## 8.2. Funcionalidades

- Criar comunicado.
- Editar comunicado.
- Publicar.
- Retirar publicação.
- Definir data de início e validade.
- Definir público.
- Consultar comunicados publicados.

Campos:
- Título.
- Conteúdo.
- Imagem opcional.
- Público.
- Data de publicação.
- Data de expiração.
- Estado.

Estados:
- Rascunho.
- Publicado.
- Expirado.
- Retirado.

Público inicial:
- Toda a igreja.

Públicos específicos e segmentação avançada ficam para evolução.

## 8.3. Critérios de aceite

**UC-NOT-01 — Publicar aviso**

Dado um comunicado preenchido, quando o responsável publicar, então ele deverá aparecer no portal do público definido.

**UC-NOT-02 — Expiração**

Dado um comunicado com validade, quando a data expirar, então ele não aparecerá entre os comunicados ativos.

---

# 9. Módulo Events — Agenda e eventos

**Prioridade: MVP**

## 9.1. Objetivo

Disponibilizar uma agenda centralizada das atividades da igreja.

## 9.2. Funcionalidades

- Criar evento.
- Editar evento.
- Publicar evento.
- Cancelar evento.
- Consultar calendário mensal.
- Consultar próximos eventos.
- Consultar detalhes do evento.

Campos:
- Título.
- Descrição.
- Data e hora de início.
- Data e hora de término.
- Local.
- Responsável.
- Público.
- Estado.

Estados:
- Rascunho.
- Publicado.
- Cancelado.

## 9.3. Regras

- Data final deve ser posterior à inicial.
- Eventos em rascunho não aparecem para membros.
- Eventos cancelados permanecem visíveis com indicação de cancelamento.
- Eventos publicados podem ser consultados no calendário.
- Inscrição com controle de vagas não faz parte do MVP.

## 9.4. Critérios de aceite

**UC-EVE-01 — Criar evento**

Dado um evento com dados válidos, quando o responsável publicar, então o evento aparecerá no calendário.

**UC-EVE-02 — Data inválida**

Dado um evento cuja data final antecede a inicial, quando tentar salvar, então o sistema bloqueará a operação.

**UC-EVE-03 — Cancelar evento**

Dado um evento publicado, quando for cancelado, então continuará visível com o estado Cancelado.

---

# 10. Administração e permissões

**Prioridade: MVP**

## 10.1. Objetivo

Controlar os acessos sem exigir que todos os usuários conheçam as configurações técnicas da plataforma.

## 10.2. Perfis iniciais

| Perfil | Permissões |
|---|---|
| Administrador | Configurações e gestão geral |
| Secretaria | Members, convites, avisos e eventos |
| Membro | Próprio perfil, avisos e eventos |

Atribuições adicionais deverão ser possíveis futuramente.

## 10.3. Regras

- Cada usuário pode ter mais de uma função.
- As permissões são verificadas no servidor e no banco.
- Usuário comum não acessa telas administrativas.
- Secretaria não acessa automaticamente informações financeiras ou pastorais.
- Administrador não deve receber acesso irrestrito a dados confidenciais apenas por administrar a plataforma.
- A concessão e revogação de permissões deve gerar registro de auditoria.

## 10.4. Auditoria

Registrar, no mínimo:
- Login e falhas de autenticação relevantes.
- Convites enviados e ativados.
- Alterações de permissões.
- Importações.
- Criação e desativação de membros.
- Publicação e retirada de comunicados.
- Alterações e cancelamentos de eventos.

Cada registro deverá identificar usuário, ação, data e entidade afetada.

---

# 11. Módulos futuros

Os módulos abaixo fazem parte da visão do produto, mas não integram a primeira entrega.

## 11.1. Sunday School — EBD

Objetivo: administrar as classes de Escola Bíblica Dominical.

Funcionalidades previstas:
- Cadastro de classes.
- Cadastro de departamentos.
- Professores e auxiliares.
- Alunos.
- Matrículas.
- Responsáveis por crianças.
- Frequência.
- Visitantes.
- Escalas de professores.
- Relatórios de presença.

Primeiro recorte futuro:
- Classes.
- Professores.
- Alunos.
- Chamada por aula.
- Relatório de frequência.

## 11.2. Finance — Financeiro

Objetivo: registrar movimentações e permitir prestação de contas.

Funcionalidades previstas:

**Receitas**
- Dízimos.
- Ofertas.
- Ofertas especiais.
- Campanhas.
- Missões.
- Contribuições destinadas.

**Despesas**
- Contas.
- Fornecedores.
- Serviços.
- Manutenção.
- Salários.
- Benefícios.
- Pagamentos recorrentes.

**Gestão**
- Contas bancárias e caixa.
- Categorias.
- Centros de custo.
- Orçamento.
- Comprovantes.
- Conciliação bancária.
- Fechamento mensal.
- Estornos.
- Relatórios.

Regras fundamentais:
- Lançamentos não são apagados; são estornados com motivo.
- Meses fechados não aceitam novos lançamentos.
- Contribuições individuais são confidenciais.
- Informações salariais têm acesso específico.
- Relatórios do conselho não devem expor contribuintes individuais.
- Reabertura de períodos exige justificativa e auditoria.

O módulo financeiro só poderá receber dados reais depois da implementação e validação dos controles de acesso.

## 11.3. Cell Groups — Células

- Cadastro de grupos.
- Líderes e anfitriões.
- Participantes.
- Visitantes.
- Encontros.
- Presença.
- Relatórios.
- Participantes com ausências recorrentes.
- Histórico de liderança e participação.

## 11.4. Pastoral

- Pedidos de oração.
- Solicitações de visita.
- Agenda de visitas.
- Histórico de acompanhamento.
- Anotações confidenciais.
- Encaminhamentos.

Acesso restrito a pessoas autorizadas pela liderança pastoral.

## 11.5. Diaconia

- Cadastro de solicitações de assistência.
- Cadastro de atendimentos.
- Distribuição de cestas e recursos.
- Controle de famílias atendidas.
- Histórico de atendimento.
- Relatórios de assistência.

Dados de assistência social devem ter acesso restrito.

## 11.6. Worship — Louvor

- Cadastro de integrantes.
- Instrumentos e funções.
- Escalas.
- Repertório.
- Cifras e tons.
- Biblioteca de músicas.
- Ensaios.
- Troca de integrantes.
- Material de apoio.

## 11.7. Media — Mídia

- Cadastro de operadores.
- Funções de operação.
- Escalas.
- Checklist dos cultos.
- Transmissões.
- Equipamentos.
- Histórico de manutenção.

## 11.8. Inventory — Patrimônio

- Cadastro de bens.
- Localização.
- Estado de conservação.
- Empréstimos.
- Devoluções.
- Almoxarifado.
- Entradas e saídas.
- Estoque mínimo.
- Relatórios.

## 11.9. Outros módulos possíveis

- Biblioteca e acervo.
- Ministério infantil.
- Recepção e visitantes.
- Cadastro de voluntários.
- Cursos e capacitação.
- Gestão de documentos e atas.
- Projetos e campanhas.
- Gestão de inscrições em eventos.

Essas áreas não devem ser implementadas sem uma necessidade identificada pela igreja.

---

# 12. Requisitos não funcionais

## 12.1. Segurança

- Autenticação segura.
- Senhas armazenadas pelo provedor de autenticação, nunca em texto puro.
- Controle de sessão.
- Autorização no servidor.
- Row Level Security (RLS) no banco.
- Separação entre dados públicos, administrativos e confidenciais.
- Proteção de arquivos.
- Auditoria de operações sensíveis.
- Backups e política de recuperação.

## 12.2. LGPD

O sistema deverá:
- Coletar apenas os dados necessários.
- Definir finalidade para cada dado pessoal.
- Restringir acesso por função.
- Permitir correção de informações.
- Preservar históricos que tenham justificativa legítima.
- Definir política de retenção.
- Proteger dados de crianças.
- Registrar operações relevantes.
- Não expor dados pessoais em relatórios públicos.

A igreja deverá definir os papéis de controlador e operador, as bases legais aplicáveis e os procedimentos de atendimento aos titulares.

## 12.3. Desempenho

- Listagens paginadas.
- Busca eficiente.
- Carregamento progressivo.
- Evitar carregar todos os membros de uma vez.
- Otimização para redes móveis.

## 12.4. Responsividade

O sistema deverá funcionar em:
- Desktop.
- Notebook.
- Tablet.
- Celular.

O uso em celular é prioritário para o portal do membro e chamadas futuras da EBD.

## 12.5. Disponibilidade e recuperação

- Mensagens amigáveis em indisponibilidade.
- Tratamento de erros.
- Backups periódicos.
- Procedimento documentado de restauração.
- Monitoramento básico da aplicação.

---

# 13. Arquitetura proposta

## 13.1. Estratégia

Para o MVP, recomenda-se um monólito modular em Next.js.

O produto deve ser dividido logicamente em módulos, sem exigir vários projetos independentes logo no início.

A separação física de aplicações poderá ser avaliada quando houver necessidade real.

Isso reduz:
- Complexidade de implantação.
- Configuração de proxy.
- Duplicação de autenticação.
- Comunicação entre aplicações.
- Custos de manutenção.
- Tempo de desenvolvimento inicial.

## 13.2. Tecnologias

| Camada | Tecnologia |
|---|---|
| Frontend | Next.js |
| Linguagem | TypeScript |
| UI | genova-church-ui |
| Banco | Supabase PostgreSQL |
| Autenticação | Supabase Auth |
| Autorização | RBAC + RLS |
| Arquivos | Supabase Storage |
| Hospedagem | A definir |
| Testes E2E | Playwright |

## 13.3. Organização lógica

- `core`: identidade, permissões e auditoria.
- `members`: membros e famílias.
- `notices`: comunicados.
- `events`: agenda.
- `sundayschool`: EBD futura.
- `finance`: financeiro futuro.
- `cellgroups`: células futuras.
- `pastoral`: pastoral futura.
- `inventory`: patrimônio futuro.

Cada módulo deverá manter seus próprios serviços, regras de negócio, validações e tabelas.

## 13.4. Banco de dados

O banco poderá utilizar schemas por domínio.

Entidades centrais:
- `members`
- `users` ou vínculo com identidade do Supabase Auth.
- `roles`
- `permissions`
- `user_roles`
- `audit_logs`

Entidades do MVP:
- `members.people`
- `members.families`
- `members.family_members`
- `notices.announcements`
- `events.events`

A identidade de autenticação deve utilizar o identificador do provedor, sem duplicar senhas na aplicação.

As políticas RLS devem ser testadas com usuários de diferentes perfis.

---

# 14. Estrutura de telas

## Área pública

1. Login.
2. Primeiro acesso.
3. Recuperação de senha.

## Portal do membro

4. Painel inicial.
5. Meus dados.
6. Minha família.
7. Comunicados.
8. Detalhe do comunicado.
9. Calendário.
10. Detalhe do evento.
11. Configurações da conta.

## Área administrativa

12. Painel administrativo.
13. Lista de membros.
14. Novo membro.
15. Detalhe do membro.
16. Editar membro.
17. Importação CSV.
18. Resultado da importação.
19. Aniversariantes.
20. Lista de comunicados.
21. Criar comunicado.
22. Lista de eventos.
23. Criar evento.
24. Usuários e permissões.
25. Auditoria.

Telas futuras deverão ser adicionadas conforme os módulos forem implementados.

---

# 15. Fases de desenvolvimento

## Fase 1 — Fundação

- Estrutura do projeto.
- UI Kit.
- Configuração do banco.
- Autenticação.
- Perfis e permissões.
- Auditoria básica.
- Layout responsivo.

**Entrega:** plataforma funcional e segura.

## Fase 2 — Members

- Cadastro.
- Edição.
- Desativação.
- Pesquisa.
- Importação CSV.
- Famílias.
- Aniversariantes.

**Entrega:** cadastro da igreja migrado para o sistema.

## Fase 3 — Portal

- Painel do membro.
- Perfil.
- Convites.
- Recuperação de senha.
- Navegação.

**Entrega:** membros conseguem acessar a plataforma.

## Fase 4 — Comunicação e agenda

- Comunicados.
- Publicação.
- Calendário.
- Eventos.
- Consulta pelo portal.

**Entrega:** comunicação centralizada.

## Fase 5 — Validação e publicação

- Testes funcionais.
- Testes de autorização.
- Testes de segurança.
- Testes responsivos.
- Testes de importação.
- Homologação pela secretaria e liderança.
- Implantação.

**Entrega:** MVP pronto para utilização real.

## Evoluções posteriores

1. EBD.
2. Financeiro.
3. Células.
4. Pastoral.
5. Diaconia.
6. Eventos avançados.
7. Worship.
8. Media.
9. Inventory.

A ordem poderá mudar conforme a necessidade e prioridade da igreja.

---

# 16. Estratégia de testes

Cada caso de uso deverá possuir critérios verificáveis e testes automatizados quando aplicável.

Categorias:

- Autenticação.
- Permissões.
- Cadastro.
- Importação.
- Pesquisa.
- Publicação.
- Consulta.
- Responsividade.
- Segurança.
- Auditoria.

Casos críticos:
- Membro não acessa dados de outro membro.
- Secretaria não acessa dados financeiros.
- Usuário sem permissão não executa ações administrativas.
- Conta bloqueada não autentica.
- Convite expirado não ativa conta.
- CSV duplicado não cria registros repetidos.
- Comunicado em rascunho não aparece para membros.
- Evento cancelado permanece identificado.
- Dados pessoais não aparecem em exportações não autorizadas.

A autenticação não deverá ser simulada nos testes de integração do fluxo real. Poderão existir testes unitários isolados com identidades simuladas, mas a suíte E2E deverá validar os controles efetivos de acesso.

---

# 17. Indicadores de sucesso do MVP

O MVP deverá ser avaliado por resultados práticos:

- Percentual de membros importados corretamente.
- Percentual de membros com conta ativada.
- Quantidade de erros na importação.
- Tempo necessário para localizar um membro.
- Quantidade de comunicados publicados.
- Quantidade de membros que acessam o portal.
- Quantidade de eventos publicados.
- Incidentes de acesso indevido.

Não é necessário criar um painel de BI no MVP. Os indicadores podem ser acompanhados por relatórios simples.

---

# 18. Decisões e pendências

Antes de iniciar a implementação, validar:

1. Quais campos existem na planilha atual?
2. Quantos membros possuem e-mail?
3. Quem poderá enviar convites?
4. Quais pessoas terão perfil de administrador?
5. Quem será responsável por publicar comunicados?
6. Quem poderá cadastrar eventos?
7. Quais dados o membro poderá editar?
8. Qual será a política de retenção de dados?
9. Onde o sistema será hospedado?
10. Qual será a rotina de backup?

Essas decisões não devem bloquear o desenho geral, mas precisam ser resolvidas antes de liberar o sistema com dados reais.

---

# 19. Definição final do MVP

O Genova Church não será lançado como um sistema com todos os departamentos implementados.

A primeira versão será uma plataforma funcional com:

- Login seguro.
- Primeiro acesso por convite.
- Cadastro de membros.
- Importação CSV.
- Portal do membro.
- Perfil pessoal.
- Comunicados.
- Agenda de eventos.
- Controle de permissões.
- Auditoria básica.

Todo o restante será desenvolvido gradualmente.

**Resultado esperado:** uma plataforma simples, segura e útil desde o primeiro dia, preparada para se tornar o ambiente digital de gestão e relacionamento da igreja.

**Princípio de desenvolvimento: primeiro resolver bem o essencial; depois ampliar.**
