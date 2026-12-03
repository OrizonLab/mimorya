# Charte de rédaction de l'interface

Pour qui écrit un texte que lit une personne : écran, bouton, message d'erreur, e-mail,
message dans Slack, Telegram ou Teams. Le lecteur est un technicien ou le gérant d'une
PME, sans formation à l'outil ni à l'informatique (ADR-229). Tout ce qu'une personne lit
suit cette charte, l'administration comprise (ADR-232), et deux contrôles la font
respecter (voir la dernière section).

## Le ton

- **Vouvoiement**, phrases courtes, à la voix active : « Vous avez déjà 10 déclencheurs »,
  pas « Le nombre maximal de déclencheurs a été atteint ».
- **Dire ce qui se passe, puis quoi faire** : « Votre mot de passe provisoire restait à
  remplacer : rien n'a été lancé. »
- **L'assistant** agit pour la personne : on écrit « l'assistant », jamais « l'agent » ni
  « le modèle », et on ne lui prête ni pensée ni sentiment.
- **Pas de nom de produit en dur** : le nom affiché vient de la marque de l'installation
  (ADR-222), jamais « Mimorya ».
- **Typographie française** : apostrophe et guillemets français (’, « ») dans les textes,
  espace avant « : », « ; », « ? » et « ! ».

## La longueur

| Texte                     | Longueur                                                                   |
| ------------------------- | -------------------------------------------------------------------------- |
| Titre d'écran ou d'onglet | 1 à 3 mots                                                                 |
| Description d'un écran    | une phrase, 160 caractères au plus, que comprend un technicien             |
| Bouton                    | un verbe à l'infinitif, 4 mots au plus : « Créer », « Retirer la demande » |
| Message d'erreur          | 2 phrases au plus : ce qui s'est passé, puis quoi faire                    |
| Confirmation              | une question qui dit ce qui sera perdu                                     |

Le détail d'un écran (ses règles, ses limites, ce qui se passe ensuite) ne va pas dans sa
description : il va sous « Comment ça marche ? », replié (composant `Help`), ou dans le
manuel (`docs/manuel/`).

## Les mots

| À éviter                  | À employer                                                     |
| ------------------------- | -------------------------------------------------------------- |
| run, exécution, opération | demande                                                        |
| agent, sous-agent         | assistant, assistant spécialisé                                |
| webhook, endpoint         | déclencheur, adresse                                           |
| token                     | jeton (le secret qu'un autre outil garde), ou ne pas le nommer |
| prompt                    | demande, consigne                                              |
| LLM, modèle de langage    | modèle d'IA, ou ne pas le nommer                               |
| payload                   | données envoyées                                               |
| droits du moment          | vos droits au moment où elle part                              |
| Opérations                | Historique                                                     |

Dans « Consommation », « jetons » nomme aussi l'unité qu'un modèle d'IA compte et que ses
fournisseurs facturent (ADR-232) : le contexte la distingue du secret.

Un identifiant technique (route de l'API, nom de permission comme `hook:manage`, nom de
table, variable `MIMORYA_*`) n'est pas renommé : quand un texte le montre, il le met entre
parenthèses après les mots qui l'expliquent (« Vous n'avez pas le droit de créer des
déclencheurs (hook:manage) »).

## Les contrôles

- **Les écrans** : `apps/web/scripts/check-wording.mjs`, lancé par `pnpm check:web`. Il lit
  chaque fichier de l'interface avec le compilateur TypeScript et n'examine que ce qui
  s'affiche : le texte entre les balises, les valeurs des attributs qui s'affichent, les
  libellés (`label`, `title`…), toute chaîne qui forme une phrase, un mot seul montré dans
  le balisage (`{'…'}`, une branche d'un choix) et chaque valeur des tables de
  `lib/labels.ts`.
- **Les messages de l'API et de l'assistant** : `crates/api/tests/wording.rs`. Il lit chaque
  chaîne en français des crates `api`, `agent`, `core` et `connectors`, hors des éléments
  de test (`#[cfg(test)]`). Une chaîne n'y est reconnue française que par un accent, une
  apostrophe ou un guillemet typographique, ou l'un de ses mots courants : l'écrire en
  français correct suffit à la faire lire.

Les deux échouent sur un terme interdit : run, webhook, token, prompt, LLM, payload,
endpoint, agent, « droits du moment ». Ils laissent de côté, chacun avec sa raison
écrite dans le test, ce que lit l'exploitant, le registre des traitements (document du
délégué à la protection des données) et ce qui ne s'adresse qu'au modèle. Une exception
nomme son fichier et un morceau de son texte, avec sa raison ; une exception qui ne
correspond plus à rien fait échouer le test.
