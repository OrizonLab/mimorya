# Consommation

L'onglet « Consommation » de l'administration dit ce que les modèles d'IA ont coûté à votre
entreprise sur les 30 derniers jours : par modèle, par rôle de chaque appel, en nombre
d'appels et de jetons. Il montre aussi la dépense du mois de l'escalade de modèle, là où il
sert le tarif de Jev, et les prix que l'exploitant donne aux modèles que la plateforme ne
tarifie pas. Il s'adresse à qui suit le budget de la plateforme ; les réglages qui
pèsent sur ces montants sont dans l'onglet « Modèle d’IA ».

## Qui y a accès

L'onglet s'ouvre à qui détient `usage:read` (« Consulter la consommation ») sur toute
l'entreprise : cette permission ne s'attribue pas sur une seule unité. Sans elle, l'onglet
n'apparaît pas.

## Lire la consommation

L'onglet présente, de haut en bas :

1. **« Coût sur 30 jours »** : la somme de toutes les lignes du tableau. La note qui suit
   rappelle que, sur votre propre clé, c'est une « estimation à partir des prix publics des
   modèles, ou de ceux que donne l’exploitant ; les modèles non tarifés comptent pour 0 ». Quand des appels sont partis sur le
   modèle de la plateforme, elle ajoute : « Sur le modèle de la plateforme, montants refacturés
   par l’exploitant. »
2. **« Escalade de modèle depuis le … »**, seulement si l'entreprise a réglé une escalade : ce
   que l'escalade a dépensé depuis le premier jour du mois, sur son budget mensuel. Une fois
   le budget atteint, les demandes gardent le modèle principal.
3. **« Tarif de Jev (TypeSafe), relevé le … »**, seulement si l'exploitant ouvre Jev ou si Jev
   a servi sur la période : son prix par million de jetons, la date du relevé et sa source.
4. **« Tarifs donnés par l’exploitant »**, seulement si l'exploitant en a donné : pour chaque
   modèle que la plateforme ne tarife pas (un modèle servi par Ollama ou par un fournisseur
   compatible OpenAI, par exemple), son prix par million de jetons en entrée et en sortie, et
   celui du cache, lu et écrit. Les appels à ces modèles sont comptés à ces prix.
5. **« Répartition par rôle »** : le coût de chaque rôle sur la période.
6. **Le tableau** : une ligne par modèle, rôle et clé, en colonnes « Modèle », « Rôle »,
   « Appels », « Jetons en entrée », « Jetons en sortie » et « Coût ». Le nom du modèle est suivi de
   son fournisseur et, pour un appel sur la clé de l'exploitant, de « modèle de la
   plateforme ».

Sans aucun appel sur la période, l'onglet affiche « Aucune consommation sur la période ».

## Coût horaire moyen

Plus bas, à qui détient aussi `settings:manage` (« Gérer les réglages ») sur toute
l'entreprise, la carte **« Coût horaire moyen »** : le salaire et les charges d'une heure de
travail, en moyenne dans l'entreprise, en euros entiers de 1 à 1 000. Il convertit en euros
les heures que l'assistant est estimé faire gagner. Laissé vide, le temps gagné est dit en
heures seulement.

Saisissez le montant dans « Coût horaire moyen chargé (euros) », puis « Enregistrer ». Videz
le champ et enregistrez pour le retirer. Chaque changement est tracé dans le journal
d'audit avec l'ancienne valeur.

## Les rôles des appels

La colonne « Rôle » et la répartition nomment ce que chaque appel a servi :

- « Modèle principal » : les appels du modèle des conversations (demandes, leçons, résumés,
  tests de connexion) ;
- « Escalade » : les appels au modèle d'escalade ;
- « Classement » : les courts appels du routeur qui classent une demande avant de choisir son
  modèle ;
- « Conseiller » : les consultations du conseiller d'Anthropic (advisor) par le modèle
  principal ;
- « Contrôle des réponses » : les relectures d'une réponse qui a des critères à tenir, dont
  celles des évaluations de compétences ;
- « Décision » : les appels du service de décision, à Jev ou au modèle principal ;
- « Recherche par le sens » : les appels au modèle d'embeddings, pour chercher dans la mémoire
  et les documents ou pour les indexer.

Le budget d'escalade compte les rôles « Escalade », « Classement » et « Conseiller ». Il ne
compte ni le contrôle des réponses, ni les décisions.

## Bon à savoir

- **Montants en USD**, comme tous les coûts et toutes les limites de la plateforme.
- **Sur la propre clé de l'entreprise**, le coût est estimé au prix public du modèle, ou au prix
  que l'exploitant a donné à un modèle dont la plateforme ne connaît pas le prix. Un modèle
  qui n'a ni l'un ni l'autre compte pour 0 : l'onglet « Modèle d’IA » le signale par le
  badge « Coût non estimé : modèle absent de la grille ». Le montant réel est celui de la
  facture de votre fournisseur.
- **Sur le modèle de la plateforme**, le coût est le montant que l'exploitant vous refacture.
  Ni son coût réel ni son coefficient de refacturation ne sont montrés. Les lignes d'un même
  modèle sont séparées selon la clé employée.
- **Jev** est appelé avec la clé TypeSafe de votre entreprise, qui paie TypeSafe directement ;
  ses appels sont comptés au rôle « Décision », au tarif affiché.
- **Le coût d'une demande** se lit dans « Historique ».
- **Pas de détail par personne** : l'onglet regroupe les appels par modèle et par rôle. Chaque
  personne retrouve ses propres appels dans l'export de ses données, depuis « Mon compte ».
- **Conservation** : la consommation est gardée cinq ans, puis supprimée. Cette durée est celle
  de la plateforme ; l'entreprise ne la règle pas.
- La dépense des évaluations des compétences sur trente jours se lit dans « Modèle d’IA » et
  dans « Compétences ».
- **Le temps gagné** s'estime à partir de l'avis de chacun sous ses réponses et du temps
  que fait gagner chaque compétence, réglé dans « Compétences ». Les montants d'IA restent en
  dollars et le coût horaire en euros : la plateforme ne convertit pas l'un dans l'autre.

## Voir aussi

- [Modèle d’IA](modele-ia.md) : la fourniture du modèle, l'escalade, le service de décision et
  les limites de coût.
- [Compétences](competences.md) : la dépense des évaluations.
- [Historique](../utilisateur/historique.md) : le coût de chaque demande.
- [Conservation des données](conservation-donnees.md) : les durées de la plateforme.

## Références

- ADR-197 (consommation gardée cinq ans), ADR-207 (rôles des appels, budget d'escalade),
  ADR-208 et ADR-210 (montants refacturés), ADR-212 (ce que l'entreprise paie), ADR-213 (tarif
  de Jev, rôle « Décision »), ADR-243 (tarifs donnés par l'exploitant), ADR-245 (coût horaire
  moyen).
- `apps/web/components/admin/usage-tab.tsx`, `apps/web/components/admin/operator-prices.tsx`,
  `apps/web/components/admin/hourly-cost-section.tsx`,
  `apps/web/lib/labels.ts`
  (`USAGE_ROLE_LABELS`, `USAGE_KIND_LABELS`).
- `crates/api/src/routes/admin/activity.rs`, `crates/db/src/repositories/usage.rs`,
  `crates/api/src/services/admin/model_escalation.rs`,
  `crates/api/src/services/admin/hourly_cost.rs`.
