# Automatisations

L'écran « Automatisations » réunit ce que l'assistant fait pour vous sans attendre un
message : un long travail en plusieurs étapes, une demande à heure fixe, ou un envoi de
vos autres outils. Chacun a son onglet, et sa page dans ce manuel.

| Onglet                | Ce qu'il fait                                                                 | Page                                      |
| --------------------- | ----------------------------------------------------------------------------- | ----------------------------------------- |
| « Missions »          | Confier un travail long, mené étape par étape, relu au regard de vos critères | [Missions](missions.md)                   |
| « Tâches planifiées » | Faire lancer une demande les jours et à l'heure que vous choisissez           | [Tâches planifiées](taches-planifiees.md) |
| « Déclencheurs »      | Donner à un autre outil une adresse et un jeton pour lancer une demande       | [Déclencheurs](declencheurs.md)           |

## Qui y a accès

- L'entrée « Automatisations » du menu est montrée à tout le monde.
- Chaque onglet n'apparaît qu'à qui peut s'en servir :
  - « Missions » avec la permission `mission:read` (« Suivre les missions ») ;
  - « Tâches planifiées » à tout le monde ;
  - « Déclencheurs » avec la permission `hook:manage` (« Créer des déclencheurs »), ou
    tant que vous possédez encore des déclencheurs après l'avoir perdue : pour les mettre
    en pause ou les supprimer.
- Chacun n'y voit que ses propres automatisations, jamais celles d'un collègue, pas même un
  administrateur.

## Ouvrir un onglet

1. Cliquez sur « Automatisations » dans le menu. Le premier onglet que vous voyez s'ouvre :
   « Missions » si vous les suivez, sinon « Tâches planifiées ».
2. Choisissez un autre onglet sous la description de l'écran. L'onglet ouvert est
   souligné ; au clavier, Tab passe d'un onglet à l'autre et Entrée l'ouvre.
3. Sous chaque onglet, une phrase dit à quoi il sert, et « Comment ça marche ? » l'explique
   plus en détail : cliquez dessus, ou appuyez sur Entrée, pour l'ouvrir.

Sur un téléphone, ouvrez le menu par son bouton « Ouvrir le menu » ; les onglets se
suivent sur une ligne que l'on fait défiler du doigt.

## Bon à savoir

- **Anciennes adresses** : ces écrans étaient trois entrées du menu. Leurs anciennes
  adresses, gardées par un e-mail déjà reçu ou un favori, mènent à leur onglet :
  `/missions` à « Missions », `/scheduled-tasks` à « Tâches planifiées »,
  `/inbound-hooks` à « Déclencheurs ».
- **Vos droits au moment où elle part** : une automatisation ne garde pas les droits que
  vous aviez en la créant ; chaque demande qu'elle lance agit avec ceux que vous avez à ce
  moment-là.
- **Ce qui attend votre accord** : une demande lancée par une automatisation propose ses
  actions comme une conversation ; celles qui modifient, envoient ou suppriment quelque
  chose vous attendent dans [Validations](validations.md), avec un e-mail si vous l'avez
  choisi (voir [Mon compte](mon-compte.md)).
- **Ce qu'elle a fait** : chaque demande lancée a sa conversation et sa ligne dans
  l'[Historique](historique.md).

## Voir aussi

- [Missions](missions.md), [Tâches planifiées](taches-planifiees.md),
  [Déclencheurs](declencheurs.md) : chaque onglet en détail.
- [Historique](historique.md) : ce que chaque demande a fait.
- [Rôles](../administration/roles.md) : les permissions `mission:read` et `hook:manage`.

## Références

- ADR-229 (menu en sept entrées, onglets d'« Automatisations », permission des
  déclencheurs), ADR-080 et ADR-081 (tâches planifiées), ADR-089 et ADR-090 (missions),
  ADR-109 et ADR-110 (déclencheurs).
