# Conservation des données

L'onglet « Conservation des données » de l'administration règle combien de temps votre
entreprise garde trois sortes de données avant que la plateforme ne les supprime : les
conversations, les mémoires épisodiques et les mémoires personnelles des comptes
désactivés. Chaque entreprise, responsable de ses traitements, choisit ces durées dans les
bornes de la plateforme. Un raccourcissement attend une semaine avant de s'appliquer, pour
laisser le temps de revenir en arrière.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

L'onglet s'ouvre à qui détient `retention:manage` (« Régler la conservation des données »)
sur toute l'entreprise ; cette permission ne s'attribue pas sur une seule unité. Elle est non
délégable : l'assistant ne l'exerce jamais. Elle est distincte de `settings:manage` : qui
règle les autres paramètres de l'entreprise ne règle pas la conservation, car raccourcir une
durée supprime des données. Sans cette permission, l'onglet n'apparaît pas.

## Les trois durées

La carte « Durées de conservation » présente trois champs :

- **« Conversations (mois) »** : une conversation sans activité depuis cette durée
  est supprimée entière, avec ses messages, ses demandes et leurs étapes, ses validations, ses
  missions, son résumé et son fil dans une messagerie. Un message, un renommage ou un
  archivage compte comme une activité. Une conversation encore active perd, elle, ce
  qu'elle contient de plus ancien que cette durée (voir
  [Conversation encore active](#conversation-encore-active)). De 1 à 60 mois ; 24 mois pour
  la plateforme.
- **« Mémoires épisodiques (mois) »** : les mémoires épisodiques enregistrées depuis plus de
  cette durée sont supprimées. De 1 à 36 mois ; 12 mois pour la plateforme.
- **« Mémoires personnelles d’un compte désactivé (jours) »** : la mémoire personnelle d'un
  compte désactivé depuis plus de cette durée est supprimée. Un compte réactivé avant ce terme
  retrouve sa mémoire. De 7 à 90 jours ; 30 jours pour la plateforme.

Sous chaque champ, l'écran dit si la durée est « Durée choisie par votre entreprise. » ou
« Durée de la plateforme, faute d’un choix de votre entreprise. », puis ses bornes et la durée
de la plateforme, enfin ce que la purge supprime sous cette durée, par exemple « La purge
supprime les mémoires épisodiques enregistrées depuis plus longtemps. ».

## Changer une durée

1. Saisissez la nouvelle durée dans son champ.
2. Cliquez sur « Enregistrer » (actif seulement si une durée a changé).
3. Si une durée devient plus courte que celle que la purge applique, confirmez le message.
   Il commence par « Dans 7 jours, la purge supprimera ce qui n’est plus gardé, sans retour
   possible. », dit chaque durée raccourcie et ce que la purge supprime sous elle, puis
   demande « Raccourcir cette durée ? » (« Raccourcir ces durées ? » s'il y en a plusieurs).
   Refusé, rien n'est envoyé.

Un allongement s'applique aussitôt. Un raccourcissement s'applique sept jours plus tard :
d'ici là, la purge garde la durée précédente, et l'écran le dit sous le champ (« Raccourcie à
… : la purge l’applique à partir du …, et garde d’ici là … »). Un second raccourcissement dans
la semaine garde la durée qui s'appliquait encore. Chaque changement est inscrit au journal
d'audit (`retention.configured`), avec la durée d'avant, celle d'après et l'attente
éventuelle.

## Revenir à la durée de la plateforme

Il n'y a pas de bouton pour cela : saisissez la durée de la plateforme, affichée sous le champ,
et enregistrez. C'est un changement comme un autre, qui attend sa semaine s'il raccourcit.

## Ce que vivent les utilisateurs

Une purge passe chaque heure. Une conversation restée inactive au-delà de la durée disparaît
de la liste de chacun, avec tout ce qu'elle contient ; une conversation encore active garde
sa place dans la liste, mais perd ses messages plus anciens que la durée ; une mémoire
supprimée n'est plus retrouvée par l'assistant. Chaque purge est inscrite au journal d'audit
de l'entreprise (`conversation.purged`, `conversation.messages_purged`, `memory.purged`), avec
des nombres seulement, jamais un contenu ni un titre.

### Conversation encore active

Une conversation toujours utilisée n'est jamais supprimée entière, mais la durée
« Conversations » s'applique aussi à ce qu'elle contient. À chaque passage, la
purge en retire :

- les messages écrits avant la durée ;
- les demandes terminées avant la durée, avec leurs étapes et leurs validations ;
- les missions terminées avant la durée.

La conversation garde sa date de dernière activité et sa place dans la liste. En tête de ce
qu'il en reste, son propriétaire lit « La plateforme a supprimé les messages de cette
conversation antérieurs au …, avec les demandes qu’ils avaient lancées, selon la durée de
conservation fixée par votre entreprise. ». Si le résumé de ses premiers messages en reflétait un qui a
été supprimé, ce résumé est effacé : l'assistant ne relit plus les messages qu'il couvrait,
et la conversation le dit (voir
[Conversations](../utilisateur/conversations.md)). Un nouveau résumé est écrit quand la
conversation grandit à nouveau.

Une conversation dont une demande est en cours ou attend une validation est laissée telle
quelle jusqu'au passage qui suit sa fin. Une conversation renommée récemment, dont tous les
messages sont anciens, peut ainsi se retrouver vide.

## Ce que la plateforme garde pour des durées fixes

Certaines durées sont celles de la plateforme pour toutes les entreprises ; cet onglet ne les
règle pas :

- les sessions terminées (déconnexion, inactivité ou échéance) : 30 jours ;
- le journal d'audit : cinq ans, ses entrées les plus anciennes supprimées sans rompre sa
  vérification (voir [Journal d’audit](journal-audit.md)) ;
- la consommation des modèles : cinq ans (voir [Consommation](consommation.md)) ;
- l'issue de chaque demande et la réponse de la personne sur le temps gagné : 25 mois, de
  quoi comparer douze mois aux douze précédents, quelle que soit la durée des conversations.

## Bon à savoir

- **Page restée ouverte** : si un autre administrateur a changé les durées depuis l'ouverture
  de la page, l'enregistrement est refusé (« Les durées de conservation ont changé depuis
  l’ouverture de cette page : rechargez-la pour voir les durées actuelles »). Rechargez la page
  et recommencez : la confirmation nommera alors les bons raccourcissements.
- **Hors bornes** : une durée hors de ses bornes est refusée en les disant, par exemple
  « Conversations : de 1 à 60 mois ».
- **Sauvegardes** : une donnée supprimée reste dans les sauvegardes de la base jusqu'à leur
  retrait, selon la conservation que fixe l'exploitant.
- **Données exportées** : ce que l'entreprise exporte (journal d'audit dans son SIEM, exports
  personnels) relève de sa propre conservation.
- L'effacement d'un compte désactivé est une action à part, dans l'onglet « Utilisateurs ».
- Le registre des traitements reprend les durées que la purge applique, et le jour où un
  raccourcissement en attente s'appliquera.

## Voir aussi

- [Registre des traitements](registre-traitements.md) : les durées de chaque traitement.
- [Utilisateurs](utilisateurs.md) : désactiver et effacer un compte.
- [Journal d’audit](journal-audit.md) : les purges et les changements de durée tracés.
- [Mémoire](../utilisateur/memoire.md) : les sortes de mémoires.

## Références

- ADR-185 (rétention appliquée), ADR-186 (conversations gardées après leur dernière activité),
  ADR-195 (durées réglées par l'entreprise, raccourcissement retardé), ADR-196 (écran des
  durées), ADR-197 (consommation gardée cinq ans), ADR-198 (journal d'audit gardé cinq ans),
  ADR-256 (conversations actives purgées message par message).
- `apps/web/components/admin/retention/`.
- `crates/api/src/routes/admin/retention.rs`, `crates/api/src/services/admin/retention.rs`,
  `crates/core/src/retention.rs`, `crates/db/src/repositories/retention_durations.rs`.
