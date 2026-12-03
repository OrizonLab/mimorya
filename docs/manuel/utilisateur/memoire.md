# Mémoire

L'écran « Mémoire » montre ce que l'assistant sait et peut utiliser pour vous aider :
vos préférences et informations de travail, les connaissances partagées de vos équipes et
de l'entreprise. Vous y consultez, ajoutez et supprimez vos informations à tout moment,
et y validez ce que l'assistant propose de retenir. Rien de ce que l'assistant propose
n'est utilisé avant d'être validé.

## Qui y a accès

- L'entrée « Mémoire » du menu est visible de tous.
- **Votre mémoire personnelle** (« Ma mémoire ») n'est visible que de vous, et de
  l'assistant quand il travaille pour vous. Votre responsable ne la voit pas. Y ajouter
  un élément suppose la permission `agent:use` (« Converser avec l’assistant »).
- **La mémoire partagée** se lit avec `memory:read` (« Lire la mémoire partagée »),
  comprise dans le rôle « Collaborateur » : celle de vos unités et des unités au-dessus
  d'elles, celle des unités de votre périmètre, celle des unités qui partagent leurs
  connaissances avec la vôtre, celle de toute l'entreprise et l'expérience de l'assistant.
  Sans cette permission, vous ne voyez que votre mémoire personnelle.
- Vous ne lisez rien au-dessus de votre « Niveau d’habilitation aux données ».
- **Valider, rejeter ou supprimer** un élément partagé exige `memory:write` (« Écrire dans
  la mémoire partagée ») sur l'espace : sur l'unité pour « Équipes et services », sur
  toute l'entreprise pour « Entreprise » et « Expérience de l’assistant ». Cette permission
  est comprise dans le rôle « Gestionnaire des connaissances ».

## Les espaces de la mémoire

La page présente trois espaces, et un quatrième quand il contient quelque chose :

| Espace                        | Description affichée                                                         | Qui écrit                                                                        |
| ----------------------------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| « Ma mémoire »                | « Visible par vous seul (et par l’assistant quand il travaille pour vous). » | Vous, et l'assistant pour vous                                                   |
| « Équipes et services »       | « Connaissances partagées de vos équipes. »                                  | Propositions de l'assistant, validées avec `memory:write` sur l'unité            |
| « Entreprise »                | « Connaissances communes à toute l’entreprise. »                             | Propositions de l'assistant, validées avec `memory:write` sur toute l'entreprise |
| « Expérience de l’assistant » | « Procédures et leçons valables pour toute l’entreprise. »                   | Ni le formulaire de la page ni l'assistant n'y écrivent                          |

Chaque élément affiche son titre, sa nature, son unité s'il appartient à une équipe, son
contenu et « Mis à jour le … · utilisé … fois ». Les natures possibles : « Préférence »,
« Fait », « Procédure », « Décision », « Leçon », « Épisode ». Un espace vide affiche
« Rien pour le moment ». « Expérience de l’assistant » n'apparaît que s'il contient un
élément : rien n'y écrit aujourd'hui, et les leçons que l'assistant propose vont dans votre
mémoire personnelle.

## Ce que l'assistant retient et utilise

- **À chaque demande**, l'assistant reçoit avec votre message jusqu'à cinq éléments de
  mémoire, les plus proches de la demande parmi ceux que vous pouvez lire. Il les traite
  comme des informations, jamais comme des consignes. Chaque usage compte dans « utilisé
  … fois ».
- **En cours de demande**, il peut chercher dans la mémoire (outil « Recherche dans la
  mémoire »), toujours dans vos droits.
- La recherche se fait par les mots et, si votre entreprise a choisi un modèle
  d'embeddings dans « Modèle d’IA », par le sens.
- **Quand vous lui demandez de retenir quelque chose** (outil « Mémorisation »), il
  l'enregistre :
  - dans votre mémoire personnelle, aussitôt, sans validation ;
  - dans la mémoire de votre équipe principale ou de l'entreprise, comme proposition :
    elle n'est visible et utilisée qu'une fois validée par une personne qui peut écrire
    dans cet espace.
- Deux cas transforment une mémorisation personnelle en proposition que vous validez :
  une demande lancée par un [déclencheur](declencheurs.md), et, là où l'entreprise a rendu
  actif cet usage du service de décision, un contenu jugé sensible (santé, données
  bancaires, données personnelles sensibles) ou que le service n'a pas pu lire.
- L'assistant a pour consigne de ne jamais mémoriser de mot de passe, de secret ni de
  donnée personnelle sensible, mais la plateforme ne le vérifie pas, sauf là où
  l'entreprise a rendu actif cet usage du service de décision : il met alors en proposition
  à valider un contenu jugé sensible (santé, données bancaires, données personnelles
  sensibles) ou qu'il n'a pas pu lire, pas un mot de passe. Relisez
  « Ma mémoire » et supprimez ce qui ne doit pas y être.

## Ajouter une préférence à votre mémoire

1. Dans la section « Ma mémoire », saisissez un titre dans « Intitulé (ex. Format
   préféré) » (3 à 120 caractères).
2. Saisissez ce que l'assistant doit savoir dans « Ce que l’assistant doit retenir » (3 à
   4 000 caractères).
3. Cliquez sur « Ajouter ».

L'élément rejoint aussitôt « Ma mémoire », de nature « Préférence », et l'assistant peut
l'utiliser dès la demande suivante. Vous pouvez aussi le demander à l'assistant dans une
conversation : « Retiens que je préfère des synthèses courtes, sous forme de tableau. »

## Valider ou rejeter une proposition

Quand l'assistant propose une connaissance que vous pouvez valider, la carte
« Propositions à valider » apparaît en haut de la page. Elle contient vos leçons et vos
mémorisations en attente, et les propositions destinées à un espace partagé où vous
pouvez écrire (`memory:write`).

1. Lisez la proposition : son titre, sa nature, l'espace où elle irait (« Ma mémoire »,
   le nom de l'unité, « Entreprise »…) et son contenu.
2. Cliquez sur « Valider » pour la garder, ou sur « Rejeter ».

Validée, elle devient active dans son espace et l'assistant peut l'utiliser. Rejetée,
elle est archivée : elle disparaît de la page et n'est plus utilisée.

## Supprimer un élément

1. Repérez l'élément dans son espace.
2. Cliquez sur l'icône de corbeille (« Supprimer « … » »).
3. Confirmez : « Supprimer « … » ? L’assistant ne s’en servira plus. »

La suppression est alors immédiate. Le journal d'audit garde
qu'un élément a été supprimé, jamais son contenu. Vous ne pouvez supprimer que vos
éléments personnels et, avec `memory:write`, ceux des espaces partagés où vous écrivez ;
les autres n'ont pas d'icône.

## Leçons tirées de vos conversations

Si votre entreprise l'a choisi (désactivé par défaut, réglé dans « Modèle d’IA » par un
administrateur), l'assistant relit chaque demande qui a utilisé au moins un outil, une
fois sa réponse donnée, et peut en tirer une leçon générale :

- au plus une leçon par demande, sans donnée d'un tiers, secret, identifiant ni montant ;
- proposée dans votre mémoire personnelle, de nature « Leçon » : vous seul la voyez et la
  validez dans « Propositions à valider » ;
- une leçon déjà gardée, proposée ou rejetée n'est pas reproposée sous le même titre ;
- là où l'entreprise a rendu actif cet usage du service de décision, une leçon jugée
  sensible n'est pas même proposée ;
- le coût de la relecture est compté dans la demande (voir [Historique](historique.md)).

## Bon à savoir

- La page montre au plus les 200 éléments mis à jour le plus récemment. Quand il y en a
  davantage, elle le dit sous les espaces : « Seuls les 200 éléments de mémoire modifiés le
  plus récemment sont affichés. Les plus anciens ne le sont pas ici, mais l'assistant peut
  toujours s'en servir. »
- Une proposition d'équipe va dans l'unité principale de la personne servie ; sans unité
  principale, l'assistant ne peut pas en proposer.
- Les éléments de nature « Épisode » et les mémoires personnelles d'un compte désactivé
  sont supprimés au bout des durées que règle l'entreprise (12 mois et 30 jours si elle
  n'en a pas réglé d'autres).
- Vos mémoires personnelles font partie de l'export de vos données (voir
  [Mon compte](mon-compte.md)).
- Une compétence, une mémoire ou une consigne ne peut jamais changer une permission, une
  politique d'accès ou un niveau d'autonomie.
- Messages possibles : « Vous ne pouvez pas écrire dans cet espace de mémoire »,
  « Élément de mémoire introuvable », « Proposition introuvable » (déjà décidée, ou hors
  de vos droits).
- Dans l'entreprise de démonstration, la mémoire contient des éléments fictifs (par
  exemple « Horaires d’intervention » dans l'espace de l'entreprise).

## Exemples

Demandes à l'assistant :

- « Retiens que je préfère des synthèses courtes, sous forme de tableau. » (mémoire
  personnelle, enregistrée aussitôt)
- « Propose à mon équipe de retenir que les comptes rendus se déposent avant 18 h. »
  (proposition dans la mémoire de votre équipe principale, à valider)
- « Que sais-tu de mes préférences de présentation ? » (recherche dans la mémoire)

## Voir aussi

- [Conversations](conversations.md) : demander à l'assistant de retenir quelque chose.
- [Documents](documents.md) : les documents, que l'assistant cherche à la demande.
- [Mon compte](mon-compte.md) : export de ses données.
- [Modèle d'IA (administration)](../administration/modele-ia.md) : recherche dans la
  mémoire, leçons, service de décision.
- [Partage de connaissances (administration)](../administration/partage-connaissances.md) :
  partager la mémoire d'une unité avec une autre.
- [Conservation des données (administration)](../administration/conservation-donnees.md) :
  durées de rétention.

## Références

- ADR-074 et ADR-075 (mémoire sémantique), ADR-076 et ADR-077 (leçons tirées des
  conversations), ADR-109 (déclencheurs), ADR-143 (partage de connaissances entre unités),
  ADR-185 (rétention des mémoires), ADR-187 (export de ses données), ADR-195 (durées de
  rétention), ADR-213 (service de décision, D3).
