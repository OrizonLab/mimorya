# Bilan

L'écran « Bilan » montre ce que l'assistant apporte à l'entreprise : les demandes qu'il a
traitées, le temps qu'il a fait gagner, estimé, et ce que l'IA a coûté, sur une période
comparée à la précédente, regroupés par unité de l'organigramme. Il sert à la direction à
juger de ce que la plateforme rapporte. Chacun lit le sien, pour lui seul, dans « Mon
compte » (voir [Mon bilan](mon-compte.md#mon-bilan)).

## Qui y a accès

- L'entrée « Bilan » du menu n'apparaît qu'à qui détient « Consulter le bilan »
  (`value:read`) sur toute l'entreprise. Le rôle « Administrateur technique » la contient.
  Pour l'ouvrir à la direction, créez un rôle, « Direction » par exemple, qui la contient,
  et attribuez-le sur toute l'entreprise (voir [Rôles](../administration/roles.md)).
- Sans elle, l'adresse de l'écran répond « Permission requise sur toute l’entreprise :
  value:read ».
- L'assistant ne lit jamais le bilan : la permission n'est pas délégable.

## Avant de l'ouvrir : informer le CSE

Le bilan porte sur l'activité des équipes. Si votre entreprise a un comité social et
économique (CSE), informez-le avant d'ouvrir le bilan à la direction : ce qu'il mesure,
d'où viennent ses chiffres et ce qu'il ne montre pas (aucune ligne par personne, aucun
contenu de conversation), et ses limites (voir « Bon à savoir »). Le [registre des traitements](../administration/registre-traitements.md)
décrit ce traitement, « Temps gagné ».

## D'où viennent les chiffres

Rien n'est lu dans le contenu des conversations. Les chiffres viennent de ce que la
plateforme enregistre à la fin de chaque demande : son issue, les actions validées ou
refusées, la compétence utilisée, la consommation de l'IA, et la réponse de la personne à
« Cette réponse vous a-t-elle fait gagner du temps ? » (voir
[Conversations](conversations.md)). Une mission ou une tâche planifiée compte comme ses
demandes. Ces données sont gardées 25 mois : douze mois comparés aux douze précédents, et le
mois en cours.

## Choisir la période

En haut de l'écran, « Période » propose quatre choix. Chacun est comparé à une période
aussi longue qui la précède. Les mois sont ceux du fuseau de la plateforme.

| Période                 | Ce qu'elle couvre                                     | Comparée à                                                | Évolution     |
| ----------------------- | ----------------------------------------------------- | --------------------------------------------------------- | ------------- |
| « Mois en cours »       | Du 1er du mois à maintenant                           | Le mois précédent, du 1er au même jour et à la même heure | Jour par jour |
| « Mois précédent »      | Le mois précédent entier                              | Le mois d'avant, entier                                   | Jour par jour |
| « Trois derniers mois » | Le mois en cours et les deux précédents, à maintenant | Les trois mois d'avant, aussi longtemps                   | Par semaine   |
| « Douze derniers mois » | Le mois en cours et les onze précédents, à maintenant | Les douze mois d'avant, aussi longtemps                   | Par mois      |

Sous le choix, l'écran rappelle les jours lus, par exemple « Du 1 déc. 2026 au 4 déc. 2026,
comparé à la période du 1 nov. 2026 au 4 nov. 2026. ». Sans aucune demande terminée sur la
période, il le dit : « Aucune demande ne s’est terminée sur cette période : il n’y a encore
rien à mesurer. »

## Les quatre chiffres

| Chiffre                           | Ce qu'il compte                                                                                                                                                                                                                                                                                              |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| « Demandes traitées »             | Les demandes terminées, qu'une action y ait été refusée ou non ; ni celles qui ont échoué, ni celles qui ont été arrêtées.                                                                                                                                                                                   |
| « Heures gagnées (estimation) »   | Le temps gagné estimé (voir ci-dessous). Avec un coût horaire moyen saisi, il est converti en euros : « soit environ 83 €, à 40 € de l’heure ». Sans aucune estimation sur la période, l'écran dit « Aucune estimation ».                                                                                    |
| « Coût de l’IA »                  | Ce que l'IA a coûté à l'entreprise, en dollars US : le montant qu'elle paie, jamais le coût de l'exploitant (voir [Consommation](../administration/consommation.md)). Sur sa propre clé, une estimation aux prix publics des modèles, ou à ceux que donne l'exploitant ; un modèle non tarifé compte pour 0. |
| « Coût de l’IA par heure gagnée » | Le coût de l'IA divisé par les heures gagnées, en dollars US ; « Aucune heure estimée » sans heure gagnée.                                                                                                                                                                                                   |

Sous chaque chiffre, « Période précédente : » donne celui de la période comparée, et son
évolution en pourcentage quand elle se calcule.

Le coût de l'IA reste en dollars, la devise que facture le fournisseur ou l'exploitant :
la plateforme ne connaît aucun taux de change et n'en invente pas. Les euros ne viennent que
des heures gagnées, au coût horaire moyen chargé que l'administration saisit dans l'onglet
« Consommation ». Sans lui, le temps gagné reste en heures.

## Comment le temps gagné est estimé

Cliquez sur « Comment le temps gagné est-il estimé ? » sous les chiffres. Pour chaque
demande terminée sans action refusée, on retient :

1. la réponse de la personne (« Non » compte zéro, « 1 h ou plus » une heure) ;
2. sans réponse, le temps que l'administration a donné à la compétence utilisée (voir
   [Compétences](../administration/competences.md)) ;
3. sinon, rien.

Une demande qui a échoué, qui a été arrêtée ou dont une action a été refusée ne compte
aucun temps. Le détail dit combien de demandes de la période sont estimées d'après la
réponse de la personne, d'après leur compétence, et combien restent sans estimation.

## Évolution

« Évolution » dessine une mesure à la fois, choisie parmi « Heures gagnées (estimation) »,
« Demandes traitées » et « Coût de l’IA », en barres, jour par jour, semaine par semaine ou
mois par mois selon la période. Survolez une barre pour lire sa valeur. « Voir le tableau
de l’évolution » donne les mêmes chiffres en tableau, lisible au clavier et par un lecteur
d'écran.

## Par unité

Le tableau « Par unité » donne, pour chaque unité de l'organigramme, les personnes actives
(celles dont au moins une demande a été traitée sur la période : une demande échouée ou
arrêtée ne compte pas, puisque la ligne ne compte que les demandes traitées), les demandes traitées et les
heures gagnées. Les unités sont listées par nom, jamais classées.

- Une unité de moins de cinq personnes actives sur la période est comptée
  dans « Autres », avec les personnes sans unité et les unités supprimées depuis.
- « Autres » réunit au moins cinq personnes, ou aucune : s'il en réunissait de une à
  quatre, le total de l'entreprise moins les unités montrées donnerait leurs chiffres.
  La plus petite unité y est alors ajoutée, jusqu'à ce qu'il en réunisse cinq.
- Une demande compte dans l'unité principale de la personne au moment où elle s'est
  terminée.
- Deux unités de même nom sont désignées par leur place dans l'organigramme
  (« Néo Maintenance › Lyon › Atelier », « Néo Maintenance › Lille › Atelier »), même
  quand l'une des deux est comptée dans « Autres ».

Aucune ligne ne nomme une personne. Dans une entreprise où moins de cinq personnes font
des demandes, seule la ligne « Autres » apparaît : c'est toute l'entreprise, comme les
chiffres du haut.

## Compétences les plus utilisées

Les dix compétences les plus utilisées sur la période, avec leurs demandes et le temps
qu'elles ont fait gagner. Une demande est comptée sous la compétence qui lui a donné son
temps : celle dont le temps est le plus grand, quand elle en a utilisé plusieurs.

Dans le bilan de l'entreprise, une compétence que moins de cinq personnes ont utilisée dans une demande traitée sur
la période n'est pas listée : sa ligne serait sinon le chiffre de ces seules personnes,
celle par exemple que tient seule la personne chargée de la paie. Dans « Mon bilan »,
chacun voit toutes les siennes. Une compétence non listée, ou supprimée depuis, garde ses
demandes dans les totaux.

## Validations et avis

- « Actions soumises à validation » : la part des actions validées et celle des actions
  refusées, parmi celles qu'une personne a décidées.
- « Demandes avec un avis sur le temps gagné » : la part des demandes où la personne a
  répondu à la question, parmi celles qui pouvaient la recevoir (terminées sans action
  refusée).

## Télécharger en CSV

« Télécharger en CSV » enregistre les chiffres de l'écran en un fichier lisible par un
tableur, nommé d'après les jours de la période (par exemple
`bilan-2026-11-01-au-2026-11-30.csv`). Chaque ligne dit sa rubrique (« Période »,
« Période précédente », « Évolution », « Unité », « Compétence »), son élément, sa mesure
et sa valeur. Le fichier ne contient que les agrégats de l'écran, jamais le chiffre d'une
personne ni le contenu d'une conversation.

## Rapport mensuel

Qui détient `value:read` sur toute l'entreprise peut recevoir chaque mois le bilan par
e-mail : dans « Mon compte », section « E-mails reçus », cochez « Le rapport mensuel du
bilan », puis « Enregistrer ». Il n'est envoyé à personne tant que personne ne l'a coché.

- **Quand** : le premier jour ouvré du mois, à partir de 8 h (heure de Paris). Un samedi,
  un dimanche ou un jour férié le repousse au jour ouvré suivant.
- **Ce qu'il contient** : pour le mois écoulé, comparés au mois d'avant, les quatre
  chiffres du haut de l'écran : demandes traitées, heures gagnées estimées (et leur valeur
  en euros si le coût horaire moyen est saisi), coût de l'IA payé par l'entreprise, coût
  de l'IA par heure gagnée ; puis comment le temps gagné est estimé et un lien vers
  « Bilan ». Comme l'écran, il dit « aucune estimation » plutôt que zéro quand aucune
  demande du mois n'a été estimée. Ni unité, ni personne, ni contenu de conversation.
- **Une fois par mois** : un rapport coché après son envoi arrive le mois suivant. Qui
  perd `value:read` ne le reçoit plus, même coché.
- **Tracé** : chaque envoi est inscrit au journal d'audit, sans l'adresse ni les chiffres.

## Bon à savoir

- **Une estimation, pas une mesure.** Le temps gagné dépend des réponses des personnes et
  des temps donnés aux compétences. Plus les personnes répondent, plus il est juste ; la
  part des demandes avec un avis le dit.
- **Des chiffres à partir de la mise à jour qui les enregistre.** Les demandes terminées
  avant cette mise à jour ne sont pas comptées.
- **Un compte effacé** : ses demandes restent comptées dans son unité, sans lui ; il ne
  compte plus parmi les personnes actives.
- **Ce que le seuil de cinq personnes ne couvre pas.** Il porte sur les lignes des unités
  et des compétences, sur toute la période. Un point de l'évolution, un jour où une seule
  personne a travaillé, une entreprise de moins de cinq personnes, ou la différence entre
  deux lectures (le mois en cours relu quelques minutes plus tard, un trimestre moins ses
  mois) peuvent ne refléter l'activité que de quelques personnes. Dites-le au CSE ; le
  bilan sert à suivre l'apport de l'assistant, pas le travail de chacun.
- **Une entente le contourne.** Les personnes sont comptées, pas les demandes : cinq
  demandes d'une même personne restent une personne. Mais quatre personnes qui se mettent
  d'accord pour utiliser une compétence, en répondant « Non » à la question du temps gagné,
  la font lister et peuvent déduire la part de la cinquième.

## Voir aussi

- [Mon compte](mon-compte.md#mon-bilan) : son propre bilan.
- [Conversations](conversations.md) : la question sur le temps gagné.
- [Compétences](../administration/competences.md) : le temps gagné par une compétence.
- [Consommation](../administration/consommation.md) : le coût horaire moyen chargé et le
  détail du coût de l'IA.
- [Rôles](../administration/roles.md) : donner `value:read`.

## Références

- ADR-245 (issue des demandes, avis de la personne, temps des compétences), ADR-246
  (écran « Bilan » et « Mon bilan »), ADR-247 (rapport mensuel), ADR-212 (montants payés
  par l'entreprise).
- `apps/web/app/(app)/value/page.tsx`, `apps/web/components/value-report/`,
  `crates/api/src/routes/value_report.rs`, `crates/api/src/services/value_report/`,
  `crates/core/src/value_report/`, `crates/db/src/repositories/value_report.rs`,
  `crates/api/src/services/value_report/monthly/` (rapport mensuel),
  `crates/core/src/working_days.rs` (jours ouvrés).
