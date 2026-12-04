# Manuel de Mimorya

Ce manuel explique comment utiliser la plateforme, écran par écran : d'abord pour toute
personne qui converse avec l'assistant, puis pour les administrateurs d'une entreprise.
Il décrit la version du dépôt où vous le lisez : celle de votre installation si vous
l'ouvrez à son étiquette, à partir de la première version qui le contient.

Installer ou exploiter le serveur relève d'autres guides : [installation](../INSTALLATION.md),
[recette de la bêta](../RECETTE_BETA.md), [plan de reprise](../RECOVERY_PLAN.md).

## Comment lire ce manuel

- **Une page par écran** du menu, et une par onglet d'« Administration ». Chaque page dit à
  quoi sert l'écran, qui y a accès (les permissions), comment faire chaque tâche avec les
  libellés exacts de l'interface, ce qu'il faut savoir, et ses références (décisions
  d'architecture, ADR, de [`docs/DECISIONS.md`](../DECISIONS.md)).
- **Ce que vous voyez dépend de vos permissions** : un écran ou un bouton absent chez vous
  est réservé à d'autres rôles. Votre administrateur les attribue
  ([rôles](administration/roles.md)).
- **Les mots du manuel** ont un sens précis, donné par le [glossaire](glossaire.md).
- **Pour une IA** : chaque page suit la même structure (titre, « Qui y a accès », une
  section par tâche, « Bon à savoir », « Voir aussi », « Références ») ; le tableau
  ci-dessous en donne le sujet en une ligne. Les références mènent aux ADR, et pour
  l'administration aux dossiers du code, qui font foi. L'assistant de la plateforme lit
  ce manuel pour répondre aux questions sur son usage
  ([Conversations](utilisateur/conversations.md#poser-une-question-sur-la-plateforme)).

## Utiliser la plateforme

| Page                                                                | Sujet                                                                                            |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| [Prise en main](utilisateur/prise-en-main.md)                       | Se connecter (mot de passe, fournisseur d'identité, second facteur), le menu, ce que voit chacun |
| [Conversations](utilisateur/conversations.md)                       | Converser avec l'assistant : demandes, suivi en direct, sources, réponses vérifiées              |
| [Validations](utilisateur/validations.md)                           | Valider ou refuser une action que l'assistant propose, ses demandes et celles d'un responsable   |
| [Automatisations](utilisateur/automatisations.md)                   | Ce que l'assistant fait sans attendre un message : ses trois onglets, ci-dessous                 |
| [Missions](utilisateur/missions.md)                                 | Confier un travail long, en plusieurs étapes, dans ses limites                                   |
| [Tâches planifiées](utilisateur/taches-planifiees.md)               | Faire lancer une demande à heure fixe                                                            |
| [Déclencheurs](utilisateur/declencheurs.md)                         | Faire lancer une demande par un autre outil, avec un jeton                                       |
| [Historique](utilisateur/historique.md)                             | Suivre ses demandes : étapes, outils appelés, assistants spécialisés, coûts                      |
| [Mémoire](utilisateur/memoire.md)                                   | Ce que l'assistant retient de vous, de votre équipe et de l'entreprise, et les leçons            |
| [Documents](utilisateur/documents.md)                               | Déposer des documents, leurs versions et leur classement, que l'assistant lit et cite            |
| [Bilan](utilisateur/bilan.md)                                       | Ce que l'assistant apporte : demandes, temps gagné estimé, coût de l'IA, par unité               |
| [Mon compte](utilisateur/mon-compte.md)                             | Mot de passe, second facteur, son bilan, e-mails reçus, comptes reliés, export de ses données    |
| [Messageries instantanées](utilisateur/messageries-instantanees.md) | Converser avec l'assistant depuis Slack, Telegram ou Teams, et y valider ses actions             |

## Administrer une entreprise

L'administration s'ouvre en vue simple (six onglets) ; « Afficher l’administration
avancée » montre les autres. Voir [Premiers pas](administration/premiers-pas.md#vue-simple-et-vue-avancée).

| Page                                                                | Sujet                                                                                         |
| ------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| [Premiers pas](administration/premiers-pas.md)                      | Mettre en route une entreprise neuve, dans l'ordre                                            |
| [Organisation](administration/organisation.md)                      | Organigramme, unités, responsables, attributs des collaborateurs                              |
| [Utilisateurs](administration/utilisateurs.md)                      | Comptes, invitations, mots de passe, absences, second facteur, effacement, SCIM               |
| [Rôles](administration/roles.md)                                    | Rôles et permissions, dont celles qui ne se délèguent pas                                     |
| [Politiques d’accès](administration/politiques-acces.md)            | Refus et autorisations, proposées par un administrateur et approuvées par un autre            |
| [Circuit de validation](administration/circuit-validation.md)       | Qui valide les actions de l'assistant, niveaux d'autonomie, échéances                         |
| [Partage de connaissances](administration/partage-connaissances.md) | Ouvrir les connaissances d'une unité à une autre                                              |
| [Journal d’audit](administration/journal-audit.md)                  | Ce qui a été fait, par qui ; chaîne vérifiée ; export vers un SIEM                            |
| [Consommation](administration/consommation.md)                      | Ce que consomment les modèles, par modèle, par rôle d’appel et par clé                        |
| [Modèle d’IA](administration/modele-ia.md)                          | Fourniture du modèle, modèles des conversations et du contrôle, escalade, service de décision |
| [Connexion](administration/connexion.md)                            | Fournisseurs d'identité, domaines, second facteur exigé                                       |
| [Conservation des données](administration/conservation-donnees.md)  | Durées de rétention de l'entreprise                                                           |
| [Registre des traitements](administration/registre-traitements.md)  | Registre RGPD (article 30) tiré des réglages, export CSV                                      |
| [Connecteurs](administration/connecteurs.md)                        | Ce que l'assistant peut atteindre : serveurs MCP, OAuth, essais                               |
| [API REST](administration/connecteurs-api-rest.md)                  | Décrire une API REST opération par opération, ou l'importer d'une description OpenAPI         |
| [Messagerie et agenda](administration/connecteurs-messagerie.md)    | Microsoft 365, Google Workspace, messagerie standard (IMAP, SMTP, CalDAV)                     |
| [Passerelles](administration/passerelles.md)                        | Application Slack, bot Telegram, bot Teams                                                    |
| [Compétences](administration/competences.md)                        | Procédures de l'entreprise que l'assistant suit, propositions, évaluations                    |

## Et aussi

- [Glossaire](glossaire.md) : les mots du manuel.
- [Vision du produit](../PRODUCT_VISION.md), [sécurité](../SECURITY.md),
  [feuille de route](../ROADMAP.md) : ce que la plateforme veut être, ses garanties, où en
  est chaque fonction.
