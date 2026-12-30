language-name = English

app-title = Sunny Clock
question-what-time = What time is it?
button-answer = Answer
button-play = Play
button-save = Save
button-cancel = Cancel
button-delete = Delete
button-edit = Edit
button-back = Back

period-day = Day & Evening
period-night = Night & Morning

phase-morning = Morning
phase-day = Day
phase-evening = Evening
phase-night = Night

time-format-12h = { $time } ({ $period })

roller-hours = Hours
roller-minutes = Minutes
roller-seconds = Seconds
roller-hours-short = h
roller-minutes-short = min
roller-seconds-short = sec

feedback-correct = Well done!
correction-title = Correct time
button-next = Next
feedback-level-up = Level up! Stage { $stage }!
feedback-level-down = Let's practice Stage { $stage } together.

profile-title = Player Profiles
profile-lock-hint = Tap the padlock to keep a player at the current level. Scores still count.
profile-create = New Player
profile-edit = Edit Player
profile-name-label = Name
profile-name-suggestions = Alice, Ben, Sophie, Max, Luna, Leo
profile-avatar-label = Avatar
profile-language-label = Language
profile-stats-title = Progress & Statistics

settings-title = Settings
settings-tab-general = General
settings-tab-interface = Interface
settings-tab-graphics = Graphics
settings-resolution-title = Resolution
settings-resolution-desc = Lower resolution can make the game run more smoothly, but the picture will be less sharp.
settings-resolution-maximum = Maximum
settings-resolution-high = High
settings-resolution-medium = Medium
settings-resolution-low = Low
settings-resolution-minimum = Minimum
settings-fps-title = FPS Counter
settings-fps-desc = Show live frames per second in the top-right corner.
settings-hints-title = Hints
settings-hints-desc = Tap a glowing ? to reveal a missing number.
settings-steppers-title = Show + and − selectors
settings-steppers-desc = Show − and + buttons on rollers (hiding them reveals more numbers).
settings-clock-scale-title = Clock Size (Answer Mode)
settings-clock-scale-desc = Scale after panel slides in (50%–120%; spinning stays 100%)
settings-spin-title = Clock spin duration
settings-spin-desc = Choose 4–10 seconds. The hands slow down gently before stopping.
settings-panel-width-title = Answer Panel Width
settings-panel-width-desc = Share of the screen used by the panel (20%–50%, 5% steps)
scene-select-title = Choose a World
scene-desert-title = Golden Desert
scene-desert-desc = Warm dunes, oasis palms, and starry desert nights
scene-castle-title = Medieval Castle
scene-castle-desc = Stone towers, waving banners, and glowing torches
scene-maya_jungle-title = Mayan Jungle
scene-maya_jungle-desc = Ancient stepped pyramids, emerald vines, and bright parrots
scene-aquarium-title = Aquarium View
scene-aquarium-desc = Swimming fish, swaying coral, and the sky seen through crystal glass
scene-beach-title = Sunny Beach
scene-beach-desc = Sparkling ocean waves, coastal palms, and golden sand
scene-mountains-title = Alpine Mountains
scene-mountains-desc = Snowy peaks, pine valleys, and a cozy mountain chalet
scene-north_pole-title = North Pole
scene-north_pole-desc = Shimmering northern lights, icebergs, and a glowing snow igloo
scene-railway-title = Railway Viaduct
scene-railway-desc = Arched stone bridge, vintage steam train, and glowing station lamps
scene-sky_harbor-title = Sky Harbor
scene-sky_harbor-desc = Drifting hot-air balloons, glowing clouds, and luminous aviation dials
scene-japanese_garden-title = Japanese Garden
scene-japanese_garden-desc = Mount Fuji, koi pond ripples, sakura petals, and glowing lanterns
scene-fairy_forest-title = Fairy Forest
scene-fairy_forest-desc = Ancient oak dial, dawn mist, glowing mushrooms, and forest sparks
scene-cozy_farm-title = Cozy Farm
scene-cozy_farm-desc = Spinning wooden windmill, golden wheat fields, and barn lantern
scene-spaceport-title = Futuristic Spaceport
scene-spaceport-desc = Launch pad, mission control, a satellite and runway lights

unit-hours = { $count ->
    [one] { $count } hour
   *[other] { $count } hours
}

unit-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}

unit-seconds = { $count ->
    [one] { $count } second
   *[other] { $count } seconds
}

stats-correct-count = { $count ->
    [one] { $count } correct answer
   *[other] { $count } correct answers
}

stats-wrong-count = { $count ->
    [one] { $count } mistake
   *[other] { $count } mistakes
}

stats-streak-count = { $count ->
    [one] { $count } in a row
   *[other] { $count } in a row
}
