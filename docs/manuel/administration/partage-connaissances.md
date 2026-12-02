# Partage de connaissances

L'onglet « Partage de connaissances » ouvre les connaissances d'une unité à une autre : la
mémoire de son espace, les documents qui y sont déposés, ou les deux. Sans partage, une
équipe lit les connaissances de son unité et des unités au-dessus, jamais celles d'une
équipe sœur. Un partage permet par exemple à l'équipe Sud de profiter des consignes de
l'équipe Nord, sans donner à ses membres un rôle sur elle.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

- `policy:manage` (« Gérer les politiques d’accès »), sur toute l'entreprise, ouvre
  l'onglet : un partage est une règle d'accès. Le rôle « Administrateur technique » la
  contient.
- Un administrateur ne fait pas un partage dont il serait lui-même lecteur : un autre
  administrateur des politiques s'en charge.
- Sans la permission, l'onglet n'apparaît pas.

## Partager les connaissances d'une unité

1. Cliquez sur « Nouveau partage ».
2. Dans « Connaissances de l’unité », choisissez l'unité dont les connaissances sont
   partagées.
3. Dans « Partagées avec », choisissez l'unité qui les lira.
4. Dans « Jusqu’au niveau de sensibilité », choisissez le niveau le plus élevé partagé :
   « Public », « Interne » (choisi par défaut), « Confidentiel » ou « Restreint ».
5. Facultatif : une date dans « Jusqu’au (facultatif) ». Le partage cesse à la fin de ce
   jour.
6. Sous « Ce qui est partagé », gardez ou décochez « La mémoire de son espace » et « Les
   documents qui y sont déposés » (cochées toutes les deux d'abord).
7. Cochez « Lu aussi par les membres des unités sous celle qui reçoit le partage » si les
   unités en dessous doivent en profiter aussi.
8. Cliquez sur « Partager ». Le bouton reste grisé tant que les deux unités ne sont pas
   choisies, qu'elles sont identiques ou que rien n'est coché.

Le partage s'applique aussitôt, à l'écran comme aux recherches de l'assistant. Il est
inscrit au journal d'audit (`knowledge_share.created`).

## Lire la liste des partages

Chaque partage est une carte :

- son titre, « Unité partagée → Unité qui reçoit », par exemple « Équipe Nord → Équipe
  Sud » ;
- ce qu'il ouvre : « Mémoire », « Documents » ;
- « Échu » une fois sa date passée : il n'ouvre plus rien ;
- une phrase en clair, par exemple « Lu par les membres de l’unité « Équipe Sud » et des
  unités en dessous, jusqu’au niveau « Interne » ; sans échéance. ».

Sans partage, la page affiche « Aucun partage de connaissances ».

## Retirer un partage

1. Cliquez sur la corbeille de la carte (nommée « Retirer … »).
2. Confirmez « Retirer le partage « … » ? ».

Les membres de l'unité qui le recevait ne lisent plus ces connaissances. Le retrait est
inscrit au journal d'audit (`knowledge_share.deleted`).

Un partage ne se modifie pas : retirez-le, puis refaites-le.

## Ce que lit l'unité qui reçoit

- Ses membres lisent l'espace partagé comme celui de leur propre unité.
- Jamais au-delà du niveau de sensibilité du partage, ni au-delà de leur propre niveau
  d'habilitation.
- Jamais en écriture ni en suppression.
- Seul l'espace de l'unité partagée s'ouvre, pas celui des unités en dessous d'elle.
- Jamais la mémoire personnelle de quiconque.
- De plusieurs partages d'une même unité, le plus large l'emporte.

Le partage n'accorde aucune permission. Il élargit seulement ce que lit qui lit déjà les
connaissances de son unité, avec « Lire la mémoire partagée » (`memory:read`) ou
« Consulter les documents » (`document:read`). Le rôle « Collaborateur » contient les deux.
Qui ne lit rien n'y gagne rien ; qui lit déjà tout non plus.

## Bon à savoir

Refus fréquents, affichés tels que le serveur les dit :

- « Vous seriez parmi les lecteurs de ce partage : un autre administrateur doit le
  faire » : vous êtes membre de l'unité qui reçoit, ou d'une unité en dessous si elles sont
  comprises.
- « Les membres de cette unité lisent déjà les connaissances de l’unité qui la contient » :
  l'unité qui reçoit est déjà sous l'unité partagée.
- « Les connaissances de cette unité sont déjà partagées avec celle-ci » : un partage par
  couple d'unités.
- « Partagez la mémoire, les documents, ou les deux ».
- « La date d’échéance doit être dans le futur ».

Autres points :

- **Un partage dans un sens.** Partager l'équipe Nord avec l'équipe Sud n'ouvre pas
  l'équipe Sud à l'équipe Nord : faites un second partage pour l'autre sens.
- **Une unité partagée ne se supprime pas.** Une unité qui partage ou reçoit un partage ne
  peut être supprimée qu'une fois ses partages retirés (voir
  [Organisation](organisation.md#supprimer-une-unité)).
- **Démonstration.** Les équipes Nord et Sud n'existent que dans l'entreprise de
  démonstration « Néo Maintenance ».

## Voir aussi

- [Organisation](organisation.md) : les unités et leurs espaces.
- [Politiques d’accès](politiques-acces.md) : les autres règles d'accès.
- [Mémoire](../utilisateur/memoire.md) : ce que l'assistant retient, par espace.
- [Documents](../utilisateur/documents.md) : dépôt et espaces des documents.

## Références

- ADR-143 (partage de connaissances entre unités), ADR-144 (son écran).
- `apps/web/components/admin/knowledge-shares/`,
  `crates/api/src/routes/admin/knowledge_shares.rs`,
  `crates/api/src/services/admin/knowledge_shares.rs`, `crates/core/src/knowledge_shares/`,
  `crates/core/src/memory.rs`.
