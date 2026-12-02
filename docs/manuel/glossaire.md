# Glossaire

Les mots du manuel, dans le sens qu'ils ont dans la plateforme. Classés par sujet.

## La plateforme

- **Plateforme** : l'application, installée par un exploitant sur un serveur, où
  travaillent une ou plusieurs entreprises.
- **Exploitant** : qui installe et fait tourner le serveur (sauvegardes, mises à jour,
  commandes `mimorya-admin`). Il fournit éventuellement le modèle d'IA aux entreprises.
  Voir le [guide d'installation](../INSTALLATION.md).
- **Entreprise** : un espace étanche de la plateforme, avec ses comptes, ses données et
  ses réglages. Aucune entreprise ne voit les données d'une autre.
- **Démonstration** : l'entreprise fictive « Néo Maintenance », ses données et son
  connecteur d'interventions, présents dans la pile de démonstration seulement. Le menu
  porte « Données fictives » sous le nom de l'entreprise, et l'onglet « Connecteurs »
  marque le connecteur « Démonstration » ; ses mémoires, documents et conversations ne
  portent pas de marque à eux.

## L'assistant et son travail

- **Assistant** : l'IA de la plateforme. Il agit avec les droits de la personne qu'il
  sert, jamais au-delà ; son nom est celui que l'exploitant donne à l'installation.
- **Conversation** : un fil d'échanges avec l'assistant. Il garde un résumé des messages
  les plus anciens d'une longue conversation.
- **Demande** : une exécution de l'assistant (« run » dans le code et les pages
  d'administration) : la réponse à un message, une tâche planifiée qui part, un envoi à un
  déclencheur, une étape d'une mission. Son état : « En file », « En cours », « Validation
  requise », « Terminée », « Échec » ou « Annulée ».
- **Demande de validation** : ce qu'une demande soumet à une personne avant qu'une action
  parte. Son état : « En attente », « Validée », « Refusée », « Expirée » ou « Annulée ».
- **Outil** : une capacité que l'assistant peut appeler pendant une demande : chercher
  dans la mémoire, lire un document, lister des rendez-vous, envoyer un e-mail… Chaque
  outil exige des permissions et a un niveau de risque : « Lecture », « Brouillon »,
  « Modification », « Impact externe » ou « Irréversible ».
- **Connecteur** : ce qui donne à l'assistant les outils d'un système : un serveur MCP,
  une API REST, Microsoft 365, Google Workspace, la messagerie de l'entreprise.
- **Validation** : l'accord d'une personne, demandé avant qu'une action de l'assistant
  parte. Ce qui est validé part tel quel ; un refus l'arrête.
- **Niveau d'autonomie** : ce que l'assistant peut faire de lui-même avec un outil que la
  personne a le droit d'utiliser : « Lecture seule », « Proposition », « Exécution après
  validation » ou « Autonomie limitée ».
- **Assistant spécialisé** (« sous-agent » dans les décisions d'architecture) : un
  assistant auquel une demande confie une partie de son travail, avec une part de son
  budget ; son travail apparaît dans le détail de la demande, dans « Historique ».
- **Mission** : un travail long que l'assistant mène en plusieurs étapes, dans des limites
  (nombre d'étapes, coût), jusqu'à un résultat relu.
- **Tâche planifiée** : une demande que la plateforme lance d'elle-même à l'heure choisie.
- **Déclencheur** : une adresse à laquelle un autre système envoie un contenu, avec un
  jeton, pour lancer une demande au nom de son auteur. Le créer demande la permission
  `hook:manage`.
- **Automatisations** : l'écran qui réunit missions, tâches planifiées et déclencheurs.
- **Historique** : l'écran des demandes faites pour vous et de ce que chacune a fait
  (anciennement « Opérations »).
- **Compétence** : une procédure de l'entreprise, écrite par ses administrateurs, que
  l'assistant charge et suit quand une demande s'y prête. L'assistant peut en proposer ;
  seuls les administrateurs les activent.
- **Mémoire** : ce que l'assistant retient d'une conversation à l'autre : pour vous
  (personnelle), pour votre unité, pour toute l'entreprise, et les **leçons** qu'il tire de
  ses demandes passées.
- **Document** : un fichier déposé (PDF, Word, texte) dont l'assistant lit et cite les
  passages, dans la limite de ce que la personne servie a le droit de lire.

## Les droits

- **Unité** : un nœud de l'organigramme (direction, service, équipe). Chaque personne a une
  unité principale.
- **Responsable** : la personne qui dirige une unité. Avec la permission
  `approval:decide`, elle valide les actions des membres de son unité, pour les niveaux de
  risque que l'administration lui confie (« Circuit de validation »).
- **Rôle** : un ensemble de permissions attribué à une personne, pour toute l'entreprise,
  pour une unité (avec ou sans ses sous-unités) ou pour ses seules ressources.
- **Permission** : un droit précis, nommé dans le code (`document:read`,
  `policy:manage`…).
- **Permission non délégable** : une permission que l'assistant n'exerce jamais pour vous,
  même si vous la détenez : les permissions d'administration (sauf la lecture de la
  consommation, `usage:read`), valider une action (`approval:decide`), déposer un
  document (`document:write`) et créer des déclencheurs (`hook:manage`). Sans rapport avec le remplaçant désigné pendant une absence.
- **Politique d'accès** : une règle qui refuse ou accorde un accès au-delà des rôles. Un
  refus s'écrit aussitôt ; une autorisation, proposée par un administrateur, attend
  l'accord d'un autre.
- **Sensibilité** : le niveau de protection d'une donnée : « Public », « Interne »,
  « Confidentiel » ou « Restreint ». Une personne ne lit que ce que son habilitation lui
  ouvre.

## Le modèle d'IA

- **Modèle** : le modèle de langage qui fait réfléchir l'assistant (Claude d'Anthropic par
  défaut).
- **Fourniture du modèle** : qui paie le modèle d'une entreprise. Formule « clé du
  client » : l'entreprise saisit sa propre clé. Formules réglées par l'exploitant : sa clé,
  dans un plafond mensuel, ou sur un crédit prépayé.
- **Modèle de contrôle** : le modèle qui relit une réponse avant qu'elle parte, quand des
  critères doivent être tenus.
- **Escalade de modèle** : le passage, pour une demande difficile, à un modèle plus
  capable, dans un budget mensuel.
- **Service de décision** : de petites décisions prises par un moteur dédié ou par le
  modèle (quel modèle pour une demande, quelles compétences présenter à l'assistant au
  départ d'une demande, si une mémoire est
  sensible, si un contenu externe cache des instructions…).

## La connexion et la conformité

- **Fournisseur d'identité** : le service de connexion de l'entreprise (Microsoft Entra,
  Google, Okta…), par OpenID Connect ou SAML.
- **Second facteur** : un code à six chiffres d'une application d'authentification,
  demandé après le mot de passe.
- **SCIM** : le protocole par lequel un fournisseur d'identité crée, change et désactive
  lui-même les comptes.
- **Passerelle** : l'application Slack, le bot Telegram ou le bot Teams de l'entreprise,
  par lesquels on converse avec l'assistant hors de la plateforme.
- **Journal d'audit** : la trace de ce qui a été fait, par qui, quand. Ses entrées sont
  chaînées et scellées : une entrée modifiée ou retirée se voit.
- **Rétention** : la durée pendant laquelle une sorte de donnée est gardée avant d'être
  supprimée.
- **Registre des traitements** : la liste des traitements de données personnelles de
  l'entreprise, que le RGPD (article 30) exige, tirée de ses réglages.

## Voir aussi

- [Sommaire du manuel](README.md)
