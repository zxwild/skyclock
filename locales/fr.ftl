language-name = Français

app-title = Horloge du Soleil
question-what-time = Quelle heure est-il ?
button-answer = Répondre
button-play = Jouer
button-save = Enregistrer
button-cancel = Annuler
button-delete = Supprimer
button-edit = Modifier
button-back = Retour

period-day = Jour et soir
period-night = Nuit et matin

phase-morning = Matin
phase-day = Jour
phase-evening = Soir
phase-night = Nuit

time-format-12h = { $time } ({ $period })

roller-hours = Heures
roller-minutes = Minutes
roller-seconds = Secondes
roller-hours-short = h
roller-minutes-short = min
roller-seconds-short = s

feedback-correct = Bravo !
correction-title = Heure correcte
button-next = Suivant
feedback-level-up = Niveau supérieur ! Étape { $stage } !
feedback-level-down = Entraînons-nous à l'étape { $stage }.

profile-title = Profils des joueurs
profile-lock-hint = Touchez le cadenas pour garder le niveau actuel. Les résultats restent enregistrés.
profile-create = Nouveau joueur
profile-edit = Modifier le profil
profile-name-label = Prénom
profile-name-suggestions = Alice, Jules, Zoé, Max, Léa, Hugo
profile-avatar-label = Avatar
profile-language-label = Langue
profile-stats-title = Progrès et statistiques

settings-title = Paramètres
settings-tab-general = Général
settings-tab-interface = Interface
settings-tab-graphics = Graphismes
settings-resolution-title = Résolution
settings-resolution-desc = Réduire la résolution peut rendre le jeu plus fluide, mais l’image sera moins nette.
settings-resolution-maximum = Maximale
settings-resolution-high = Élevée
settings-resolution-medium = Moyenne
settings-resolution-low = Basse
settings-resolution-minimum = Minimale
settings-fps-title = Compteur FPS
settings-fps-desc = Afficher les images par seconde en haut à droite.
settings-hints-title = Indices
settings-hints-desc = Touche un « ? » lumineux pour voir le nombre manquant.
settings-steppers-title = Afficher les boutons + et −
settings-steppers-desc = Afficher les boutons − et + sur les rouleaux (masqués, plus de chiffres apparaissent).
settings-clock-scale-title = Taille de l'horloge (réponse)
settings-clock-scale-desc = Échelle après l'ouverture du panneau (50%–120% ; 100% pendant la rotation)
settings-spin-title = Durée de rotation des aiguilles
settings-spin-desc = De 4 à 10 secondes. Les aiguilles ralentissent en douceur avant de s’arrêter.
settings-panel-width-title = Largeur du panneau de réponse
settings-panel-width-desc = Part de l’écran occupée par le panneau (de 20 % à 50 %, par pas de 5 %)
scene-select-title = Choisis un monde
scene-desert-title = Désert Doré
scene-desert-desc = Dunes chaudes, oasis de palmiers et nuits étoilées
scene-castle-title = Château Médiéval
scene-castle-desc = Tours de pierre, bannières au vent et torches lumineuses
scene-maya_jungle-title = Jungle Maya
scene-maya_jungle-desc = Pyramides anciennes, lianes émeraude et perroquets colorés
scene-aquarium-title = Vue d'Aquarium
scene-aquarium-desc = Poissons, coraux et le ciel visible à travers la vitre
scene-beach-title = Plage Ensoleillée
scene-beach-desc = Vagues scintillantes, palmiers et sable doré
scene-mountains-title = Montagnes Alpines
scene-mountains-desc = Sommets enneigés, sapins et chalet chaleureux
scene-north_pole-title = Pôle Nord
scene-north_pole-desc = Aurores boréales, icebergs brillants et igloo lumineux
scene-railway-title = Viaduc Ferroviaire
scene-railway-desc = Pont à arches, locomotive à vapeur et lampes de gare
scene-sky_harbor-title = Port Céleste
scene-sky_harbor-desc = Montgolfières flottantes, nuages dorés et cadran d'aviation
scene-japanese_garden-title = Jardin Japonais
scene-japanese_garden-desc = Mont Fuji, étang aux carpes koï, cerisiers et lanternes
scene-fairy_forest-title = Forêt Magique
scene-fairy_forest-desc = Horloge en chêne, brume matinale et champignons lumineux
scene-cozy_farm-title = Ferme Chaleureuse
scene-cozy_farm-desc = Moulin à vent, champs de blé doré et lanterne de grange
scene-spaceport-title = Spatioport Futuriste
scene-spaceport-desc = Pas de tir, centre de contrôle, satellite et piste éclairée

unit-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}

unit-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}

unit-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}

stats-correct-count = { $count ->
    [one] { $count } bonne réponse
   *[other] { $count } bonnes réponses
}

stats-wrong-count = { $count ->
    [one] { $count } erreur
   *[other] { $count } erreurs
}

stats-streak-count = { $count ->
    [one] { $count } de suite
   *[other] { $count } de suite
}
