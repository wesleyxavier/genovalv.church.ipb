# Evidências do MVP (PRD v11.0, Fases 1 a 6)

Capturas geradas pelo Playwright durante `scripts/quality-gates.sh`. Todos os dados são fictícios.

- Resultado dos testes: [quality-gates.md](quality-gates.md).
- Cada tela tem as versões `-desktop.png` e `-mobile.png` nesta pasta.
- Os testes de tela passam pelo `axe-core` (WCAG 2.2 AA) sem violações. Leitor de tela real não foi testado.

## 1. Fundação e acesso

| Acesso | Início (Administrador) |
| --- | --- |
| ![Tela de acesso](01-fundacao-acesso-desktop.png) | ![Início](01-fundacao-inicio-desktop.png) |

| Alto contraste | Menu no celular |
| --- | --- |
| ![Alto contraste](01-fundacao-alto-contraste-desktop.png) | <img src="01-fundacao-menu-mobile.png" alt="Menu no celular" width="240"> |

Outras: acesso negado, início do membro, logout bloqueado com envio pendente, navegação e bloqueio sem rede.

## 2. Membros e LGPD

| Lista com CPF mascarado | Ficha com registro de acesso |
| --- | --- |
| ![Lista de membros](02-membros-lista-desktop.png) | ![Ficha do membro](02-membros-ficha-desktop.png) |

| Cadastro com consentimento | Anonimização |
| --- | --- |
| ![Cadastro](02-membros-formulario-desktop.png) | ![Anonimização](02-membros-anonimizacao-desktop.png) |

Outras: ficha básica, perfil do próprio membro, privacidade e exportação dos dados do titular.

## 3. EBD

| Chamada no celular | Chamada pendente sem rede |
| --- | --- |
| <img src="03-ebd-chamada-mobile.png" alt="Chamada no celular" width="260"> | <img src="03-ebd-offline-pendente-mobile.png" alt="Chamada pendente sem rede" width="260"> |

| Classes | Folha de chamada A4 |
| --- | --- |
| ![Classes](03-ebd-classes-desktop.png) | ![Folha A4](03-ebd-folha-a4-desktop.png) |

Outras: turma, cadastro de classe, folha na tela, envio recusado e envio sincronizado.

## 4. Escalas

| Lista de cultos | Conflito de horário |
| --- | --- |
| ![Escalas](04-escalas-lista-desktop.png) | ![Conflito](04-escalas-conflito-desktop.png) |

Outras: ministérios e equipes, montagem, substituição, cadastro de culto, impressão e leitura sem rede.

## 5. Células

| Detalhe do grupo | Registro de reunião no celular |
| --- | --- |
| ![Grupo](05-celulas-detalhe-desktop.png) | <img src="05-celulas-reuniao-mobile.png" alt="Registro de reunião" width="260"> |

Outras: lista e cadastro de grupo.

## 6. Financeiro e missões

| Resumo do mês | Lançamentos |
| --- | --- |
| ![Resumo](06-financeiro-resumo-desktop.png) | ![Lançamentos](06-financeiro-lancamentos-desktop.png) |

| Balancete | Fechamento mensal |
| --- | --- |
| ![Balancete](06-financeiro-balancete-desktop.png) | ![Fechamento](06-financeiro-fechamento-desktop.png) |

Outras: novo lançamento, estorno, confirmação de oferta da EBD, compromissos missionários, visão da Secretaria, balancete A4 e bloqueio sem rede.

## 7. Importação de legado

| Conferência | Importação interrompida |
| --- | --- |
| ![Conferência](07-importacao-conferencia-desktop.png) | ![Interrompida](07-importacao-interrompida-desktop.png) |

Outras: escolha do arquivo, conclusão e saldo repetido.

## Limites conhecidos das capturas

- O campo nativo de arquivo mostra "Choose File" no Chromium headless. O navegador do usuário mostra o texto no próprio idioma.
- O campo nativo de data vazio mostra `dd/mm/yyyy`.
