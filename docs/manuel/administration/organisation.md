# Organisation

L'onglet « Organisation » montre l'organigramme de l'entreprise : ses unités imbriquées
sous l'unité racine, le type de chacune, son responsable et ses membres. L'organigramme
sert de repère à presque tout le reste : les rôles s'attribuent sur une unité et ses
sous-unités, la mémoire et les documents se rangent par unité, et le circuit de validation
cherche le responsable en remontant les unités. Cette page décrit aussi les attributs des
collaborateurs, que les politiques d'accès lisent.

## Qui y a accès

- **Lire l'organigramme** : `org:read` (« Consulter l’organisation »). Le rôle
  « Collaborateur », donné à chaque compte, la contient : tout collaborateur voit
  l'organigramme, sans bouton.
- **Modifier l'organigramme** : `org:manage` (« Gérer l’organisation »), sur toute
  l'entreprise. Les boutons d'ajout, de modification et de suppression n'apparaissent
  qu'avec elle.
- **Poser les attributs d'un collaborateur** : `user:manage` (« Gérer les comptes »), sur
  toute l'entreprise, depuis l'onglet « Utilisateurs ».

## Lire l'organigramme

Chaque unité affiche :

- son nom et son type : « Entreprise » (l'unité racine seule), « Établissement »,
  « Direction », « Département », « Service » ou « Équipe » ;
- « Responsable : … », si un responsable est désigné ;
- la liste de ses membres, c'est-à-dire des comptes dont c'est l'unité de rattachement.

Une note sous l'arbre rappelle : « Le responsable d’une unité est une information
organisationnelle : il n’accorde aucun droit d’accès. Les accès proviennent uniquement des
rôles attribués sur un périmètre. »

## Ajouter une unité

1. Sur la ligne de l'unité parente, cliquez sur le bouton « + » (nommé « Ajouter une
   sous-unité à … » pour les lecteurs d'écran).
2. Saisissez le « Nom » (120 caractères au plus).
3. Choisissez le « Type » : « Établissement », « Direction », « Département », « Service »
   ou « Équipe » (choisi par défaut).
4. Cliquez sur « Ajouter ».

L'unité apparaît aussitôt sous sa parente. L'ajout est inscrit au journal d'audit
(`org_unit.created`).

## Modifier une unité

1. Cliquez sur le crayon de l'unité (nommé « Modifier … »).
2. Changez ce qu'il faut :
   - « Nom » ;
   - « Type » (absent pour l'unité racine, qui reste « Entreprise ») ;
   - « Rattachée à », pour déplacer l'unité sous une autre (absent pour l'unité racine) ;
   - « Responsable (information, n’accorde aucun droit) » : un compte de l'entreprise, ou
     « Aucun ».
3. Cliquez sur « Enregistrer », ou sur « Annuler ».

Le changement s'applique aussitôt et il est inscrit au journal d'audit
(`org_unit.updated`).

Refus fréquents :

- « Le type « Entreprise » est réservé à l’unité racine ».
- « L’unité racine ne peut pas être déplacée ».
- « Une unité ne peut pas être placée sous elle-même ou sous ses sous-unités ».

## Désigner le responsable d'une unité

Le responsable se choisit dans le formulaire de modification de l'unité (voir ci-dessus).
Créez donc les comptes avant de désigner les responsables.

Le responsable n'a aucun droit du seul fait de sa position. Il sert à deux choses :

- **le circuit de validation** : quand l'entreprise confie certaines actions aux
  responsables, la plateforme cherche le responsable de l'unité de la personne, puis ceux
  des unités au-dessus. Elle retient le plus proche qui détient la permission « Valider les
  actions de son périmètre » sur cette personne, sur un compte actif (voir
  [Circuit de validation](circuit-validation.md)) ;
- **l'effacement d'un compte** : un compte qui dirige une unité ne peut pas être effacé.
  Désignez d'abord un autre responsable (voir [Utilisateurs](utilisateurs.md)).

## Supprimer une unité

1. Cliquez sur la corbeille de l'unité (nommée « Supprimer … »). L'unité racine n'en a pas.
2. Confirmez « Supprimer l’unité « … » ? ».

Une unité encore utilisée n'est pas supprimée. Le refus dit ce qui la retient, par
exemple « Unité encore utilisée : 2 membre(s), 1 habilitation(s) ». Sont comptés :

- ses sous-unités ;
- ses membres ;
- les habilitations données sur elle ;
- les éléments de mémoire de son espace ;
- les documents qui y sont déposés ;
- les partages de connaissances qui la nomment.

La note sous l'organigramme le rappelle : « Une unité qui a encore des sous-unités, des
membres, des habilitations, de la mémoire, des documents ou des partages de connaissances ne
peut pas être supprimée. »

Déplacez ou retirez d'abord ce qui la retient. Une suppression réussie est inscrite au
journal d'audit (`org_unit.deleted`, avec le nom de l'unité).

## Rattacher une personne à une unité

Le rattachement se fait depuis l'onglet « Utilisateurs », champ « Unité de rattachement »
du compte (voir [Utilisateurs](utilisateurs.md)). Une personne a une seule unité de
rattachement, ou « Aucune ». C'est cette unité qui :

- la fait apparaître parmi les membres dans l'organigramme ;
- lui ouvre la mémoire et les documents de son unité et des unités au-dessus, si elle a le
  droit de les lire ;
- désigne son responsable dans le circuit de validation. Sans unité de rattachement,
  personne ne peut valider à sa place les actions confiées aux responsables : elles sont
  refusées.

## Poser les attributs d'un collaborateur

Les attributs décrivent un collaborateur au-delà de son unité : service, site, type de
contrat… Les politiques d'accès les lisent sous `subject.attributes.<nom>` (voir
[Politiques d’accès](politiques-acces.md)).

1. Dans l'onglet « Utilisateurs », cliquez sur « Gérer » sur la ligne du compte.
2. Dans la section « Attributs », cliquez sur « Ajouter un attribut ».
3. Saisissez le « Nom » : une minuscule, puis des lettres ou des chiffres (40 caractères
   au plus), par exemple `department`.
4. Choisissez le « Type » : « Texte », « Nombre », « Oui / non » ou « Liste de textes ».
5. Saisissez la « Valeur » (200 caractères au plus pour un texte). Pour une liste, le champ
   s'appelle « Valeurs (une par ligne) ».
6. Répétez pour les autres attributs, puis cliquez sur « Enregistrer les attributs ».

L'enregistrement remplace tous les attributs du compte par ceux de la liste. Une croix
retire un attribut de la liste avant l'enregistrement.

Règles :

- 20 attributs au plus par compte ;
- un nom ne figure qu'une fois (« L’attribut « … » figure deux fois. ») ;
- un nombre doit en être un (« « … » : nombre attendu. ») ;
- un texte tient sur une ligne visible.

## Bon à savoir

- **Pas de donnée sensible dans un attribut.** Ni dans la valeur, ni dans le nom : santé,
  opinions, vie privée. Le journal d'audit nomme les attributs modifiés, jamais leurs
  valeurs, mais le nom reste visible dans le journal et dans l'éditeur de politiques.
- **Qui voit les attributs.** Leurs valeurs ne sont montrées qu'aux administrateurs des
  comptes. L'éditeur de politiques propose les noms en usage, sans les valeurs.
- **Attributs écrits hors de l'interface.** Si un compte porte un attribut d'une forme que
  l'éditeur ne sait pas montrer, la section l'affiche tel quel : « Ces attributs ont été
  écrits hors de l’interface : ils ne se modifient pas ici, pour ne pas les altérer. ».
- **Votre propre compte.** Vous ne posez pas vos propres attributs : vous pourriez lever un
  refus qui vous vise. Un autre administrateur le fait.
- **Les périmètres suivent l'organigramme.** Une habilitation donnée sur « une unité et ses
  sous-unités » couvre les unités qui s'y trouvent au moment où le droit est vérifié : une
  unité déplacée sous une autre entre dans son périmètre.
- **Changements simultanés.** Deux administrateurs qui modifient l'organigramme au même
  instant passent l'un après l'autre, chacun sur l'arbre enregistré : aucun déplacement
  croisé ne crée de boucle.
- **Démonstration.** L'organigramme de « Néo Maintenance » (direction, services, équipes
  Nord et Sud…) n'existe que dans l'entreprise de démonstration.

## Voir aussi

- [Utilisateurs](utilisateurs.md) : rattacher un compte à son unité.
- [Rôles](roles.md) : périmètres d'une habilitation.
- [Circuit de validation](circuit-validation.md) : rôle du responsable d'unité.
- [Partage de connaissances](partage-connaissances.md) : ouvrir l'espace d'une unité à une
  autre.
- [Politiques d’accès](politiques-acces.md) : conditions sur les attributs.

## Références

- ADR-019 (unité supprimée seulement si plus rien n'en dépend), ADR-020 (changements
  sérialisés), ADR-023 (attributs des collaborateurs), ADR-059 (responsable dans le
  circuit de validation), ADR-143 (partages qui retiennent une unité), ADR-189 (compte
  qui dirige une unité).
- `apps/web/components/admin/organization/`,
  `apps/web/components/admin/users/attributes-editor.tsx`,
  `crates/api/src/routes/admin/organization.rs`,
  `crates/api/src/services/admin/org_units.rs`, `crates/core/src/administration.rs`,
  `crates/core/src/approval_routing.rs`.
