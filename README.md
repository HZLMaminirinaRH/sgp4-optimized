![Logo OEL](assets/oel-logo.png)

# SGP4 Optimized — version 0.0.2

👉 Présentation de la nouvelle version sgp4-optimized

Cette version utilise la dépendance `sgp4` 2.4.0, appelée dans le code sous l’alias `sgp4_core`. Le propagateur est initialisé avec `Constants::from_elements_afspc_compatibility_mode`, en mode de compatibilité AFSPC/WGS72.

👉 Caractéristiques principales

- Propagation SGP4 à partir de fichiers TLE.
- Parallélisation avec Rayon des instants de propagation d’un satellite.
- Traitement séquentiel des propagateurs de satellites.
- Sérialisation des résultats au format JSON.
- Types d’erreurs dédiés au parsing TLE et à la propagation.

Le programme lit `satellites.tle` dans le répertoire de travail et écrit les résultats dans `output.json`. Les paramètres actuels sont définis dans le code : propagation de 0 à moins de 1440 minutes, par pas de 60 minutes.

👉 Structure :

```text
src/
├── main.rs       # Entrée principale et orchestration
├── tle.rs        # Parsing des champs TLE utilisés par le programme
├── sgp4.rs       # Initialisation et propagation via la dépendance sgp4
└── errors.rs     # Types d’erreurs liés au parsing et à la propagation
```

👉 Améliorations apportées vs implémentation standard

- Remplacement du précédent modèle simplifié par la dépendance `sgp4` 2.4.0.
- Utilisation du mode de compatibilité AFSPC/WGS72.
- Parallélisation des instants de propagation d’un satellite avec Rayon.

Aucune amélioration chiffrée de performance ni réduction d’allocations n’est annoncée : aucune comparaison reproductible avec une implémentation SGP4 et une configuration équivalentes n’est disponible.

👉 Pré-requis

- Une installation de Rust et Cargo compatible avec les dépendances du projet.
- Un fichier `satellites.tle` dans le répertoire de travail, au format attendu par le programme.

La version minimale de Rust n’est pas spécifiée dans cette version du projet.

👉 Installation

Depuis le dépôt du projet, lance :

```sh
cargo run --release
```

Le programme lit `satellites.tle` et écrit les résultats dans `output.json`.

👉 Limitations et améliorations futures

Les éléments suivants sont des pistes envisagées et ne sont pas implémentés dans cette version :

- Configurer les chemins des fichiers et les paramètres de propagation.
- Étudier le traitement parallèle de plusieurs satellites.
- Évaluer des optimisations supplémentaires, notamment SIMD, avec des mesures reproductibles.
- Étudier l’ajout de modèles de perturbations supplémentaires.
- Envisager une API distante ou la mise en cache des calculs.
- Étudier le support d’autres formats d’éléments orbitaux.

👉 Références

- Modèle SGP4 et documentation du format TLE : CelesTrak et documentation NORAD.
- Validation : tests automatisés du projet. Cette version ne revendique pas de comparaison documentée avec des éphémérides officielles.
- Standard d’entrée : format TLE (Two-Line Element Set).

## Versions prises en charge pour la sécurité

Les versions `0.0.1` et `0.0.2` reçoivent des mises à jour de sécurité.
