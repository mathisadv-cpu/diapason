# Diapason

**La meilleure IA locale, accordée à votre PC.**

Une IA locale, c'est un assistant comme ChatGPT, mais qui tourne sur votre ordinateur : gratuit, sans abonnement, utilisable hors ligne, et vos textes restent chez vous. Le problème : il en existe des milliers, et la bonne dépend de votre matériel. Trop grosse, elle rame. Trop petite, elle répond mal.

Diapason lit la configuration de votre PC et vous dit laquelle prendre, dans quelle version, à quelle vitesse elle tournera, et où la télécharger.

### [Télécharger Diapason pour Windows](https://github.com/mathisadv-cpu/diapason/releases/latest)

![Le conseil de Diapason pour un PC avec une RX 9070 XT](docs/mon-pc.png)

## Installer en trois étapes

1. Ouvrez la [dernière version](https://github.com/mathisadv-cpu/diapason/releases/latest) et téléchargez le fichier qui finit par `-setup.exe`.
2. Lancez-le. Aucun droit administrateur n'est demandé. Si Windows affiche « Windows a protégé votre ordinateur », c'est que l'installateur n'a pas de certificat payant : cliquez sur « Informations complémentaires », puis « Exécuter quand même ».
3. Ouvrez Diapason : le conseil pour votre PC s'affiche tout seul.

Ensuite, l'application se met à jour seule. À chaque démarrage, elle cherche une nouvelle version, vérifie sa signature et l'installe après un décompte que vous pouvez annuler.

## Ce que fait chaque menu

### 1. Mon PC

Diapason détecte la carte graphique, la RAM, le processeur et le disque, puis affiche l'IA la plus équilibrée, celle qui sait tout faire. Juste en dessous : la meilleure pour discuter, pour coder, pour créer des objets 3D et pour les tâches internes (résumer, trier, extraire, automatiser). Vous pouvez changer une valeur pour voir, par exemple, ce qu'apporterait plus de RAM.

### L'usage OpenJarvis

[OpenJarvis](https://github.com/open-jarvis/OpenJarvis) est l'assistant personnel local de Stanford : il enchaîne des actions avec des outils (mails, agenda, recherche, fichiers). Mon PC, Comparer et les menus des cartes ont un usage **OpenJarvis** qui désigne l'IA au meilleur rapport intelligence / vitesse pour ce travail, avec les deux commandes à copier pour la télécharger et lancer l'assistant.

![Le conseil pour OpenJarvis](docs/openjarvis.png)

### 2. Comparer

Certains veulent l'IA la plus intelligente, d'autres celle qui répond tout de suite. Un curseur va de l'intelligence à la vitesse : l'IA conseillée change à mesure que vous le déplacez.

- Un graphique place chaque IA selon sa vitesse et son intelligence.
- Le tableau se trie par vitesse, temps de réponse, intelligence, taille ou mémoire utilisée.
- Vous pouvez fixer une vitesse ou une intelligence minimale, essayer une autre carte graphique, et mettre jusqu'à quatre IA face à face.

![Le menu Comparer, avec le curseur entre intelligence et vitesse](docs/comparer.png)

![Le graphique et le face-à-face](docs/face-a-face.png)

### 3. Cartes NVIDIA

Toutes les cartes, de la RTX 5090 à la GT 1030, chacune avec l'IA qui lui convient. Choisissez la RAM (DDR5, DDR4 ou DDR3), sa quantité, le processeur et le stockage : le tableau se recalcule.

![Tableau des cartes NVIDIA](docs/nvidia.png)

### 4. Cartes AMD

La même chose, de la RX 9070 XT à la RX 550. Ici, l'onglet Modélisation 3D.

![Tableau des cartes AMD, onglet modélisation 3D](docs/amd-3d.png)

### 5. Toutes les IA, de A à Z

Plus de 1 100 IA (texte, image, vidéo, voix, 3D...) avec leur lien de téléchargement et, pour celles de texte, une indication : tient-elle sur votre PC ? Il en paraît chaque jour, donc aucune liste n'est complète : un bouton cherche aussi en direct sur Hugging Face.

![Catalogue de A à Z](docs/catalogue.png)

### Trier et choisir sa priorité

Dans tous les tableaux, un clic sur un titre de colonne trie, un deuxième inverse l'ordre, un troisième revient à l'ordre de départ. La liste de A à Z se trie aussi par taille ou par éditeur. Dans Mon PC et les menus des cartes, le bouton **Priorité** (Intelligence, Équilibre, Vitesse) refait tous les conseils.

## Les mots à connaître

| Mot | Ce que ça veut dire |
| --- | --- |
| VRAM | La mémoire de la carte graphique. Plus l'IA y tient, plus elle répond vite. |
| RAM | La mémoire du PC. Elle prend le relais quand la VRAM est pleine, en plus lent. |
| Jetons/s | La vitesse de réponse. Un jeton vaut environ trois quarts de mot. |
| Compression (Q4, Q6...) | Une version allégée de l'IA. Plus le chiffre est bas, plus elle est légère et moins elle est précise. |
| NVMe | Un SSD très rapide. Il accélère le démarrage, et certaines IA s'en servent pendant la réponse. |

## Comment les conseils sont calculés

- **Mémoire** : tailles réelles des fichiers GGUF publiés sur Hugging Face, plus le contexte, moins ce que Windows occupe.
- **Vitesse** : estimée d'après la bande passante de la carte et de la RAM, plafonnée par le processeur. Les tests automatiques comparent le calcul à sept débits relevés par des utilisateurs de llama.cpp (tolérance d'un facteur 1,6).
- **Stockage** : il sert au chargement. Certains modèles (Qwen4, Qwen 3.8 Flash Next) lisent aussi une table annexe sur le SSD pendant la réponse. L'option « Autoriser le NVMe à compléter la RAM » permet de faire déborder les modèles à experts sur le NVMe.
- **Intelligence** : note éditoriale de 0 à 100 par usage, inspirée de tests publics (Artificial Analysis, fiches des éditeurs), réduite selon la compression. Ce n'est pas une mesure officielle.
- **OpenJarvis** : calculé avec 32 000 jetons de contexte et un débit confortable de 35 jetons/s, car un agent relit beaucoup de texte et fait plusieurs appels par demande. La note vient de l'[étude OpenJarvis](https://arxiv.org/abs/2605.17172) (moyenne sur 8 tests d'agents, ramenée à notre échelle) pour les quatre modèles de la liste qui y figurent : Qwen 3.5 9B et 122B, Gemma 4 E4B et 26B. Pour les autres, elle est estimée à 60 % sur les tâches internes, 20 % sur le code et 20 % sur l'usage équilibré.
- **Note globale** : l'intelligence multipliée par un coefficient de vitesse qui plafonne une fois le débit confortable atteint. Une simple division donnerait toujours gagnante la plus petite IA.
- **Priorité** : au réglage équilibré, chaque usage a un débit confortable (28 jetons/s pour l'usage général). Vers la vitesse, ce seuil monte jusqu'à 5 fois plus haut ; vers l'intelligence, il descend d'autant.
- **3D** : VRAM annoncée par les éditeurs dans leurs dépôts.

## Développer

```powershell
npm install --global @tauri-apps/cli@2
tauri dev
```

`cargo test` dans `src-tauri` lance les tests. `python tools/build_catalog.py` rafraîchit les modèles et le catalogue.

Pour publier : changez `version` dans `src-tauri/tauri.conf.json` et `src-tauri/Cargo.toml`, puis poussez un tag `vX.Y.Z`. GitHub Actions construit, signe et publie.

## Licence

MIT. Chaque IA listée garde sa propre licence.
