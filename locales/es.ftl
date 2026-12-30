language-name = Español

app-title = Reloj Soleado
question-what-time = ¿Qué hora es?
button-answer = Responder
button-play = Jugar
button-save = Guardar
button-cancel = Cancelar
button-delete = Eliminar
button-edit = Editar
button-back = Volver

period-day = Día y tarde
period-night = Noche y mañana

phase-morning = Mañana
phase-day = Día
phase-evening = Tarde
phase-night = Noche

time-format-12h = { $time } ({ $period })

roller-hours = Horas
roller-minutes = Minutos
roller-seconds = Segundos
roller-hours-short = h
roller-minutes-short = min
roller-seconds-short = s

feedback-correct = ¡Muy bien!
correction-title = Hora correcta
button-next = Siguiente
feedback-level-up = ¡Subiste de nivel! Etapa { $stage }.
feedback-level-down = Practiquemos juntos la etapa { $stage }.

profile-title = Perfiles
profile-lock-hint = Toca el candado para fijar el nivel. Los resultados seguirán contando.
profile-create = Nuevo jugador
profile-edit = Editar perfil
profile-name-label = Nombre
profile-name-suggestions = Alicia, Mateo, Sofía, Max, Luna, Leo
profile-avatar-label = Avatar
profile-language-label = Idioma
profile-stats-title = Progreso y estadísticas

settings-title = Ajustes
settings-tab-general = General
settings-tab-interface = Interfaz
settings-tab-graphics = Gráficos
settings-resolution-title = Resolución
settings-resolution-desc = Una resolución menor puede mejorar la fluidez del juego, pero la imagen será menos nítida.
settings-resolution-maximum = Máxima
settings-resolution-high = Alta
settings-resolution-medium = Media
settings-resolution-low = Baja
settings-resolution-minimum = Mínima
settings-fps-title = Contador de FPS
settings-fps-desc = Mostrar los cuadros por segundo en la esquina superior derecha.
settings-hints-title = Pistas
settings-hints-desc = Toca un «?» brillante para ver el número que falta.
settings-steppers-title = Mostrar botones + y −
settings-steppers-desc = Mostrar botones − y + en los rodillos (al ocultarlos se ven más números).
settings-clock-scale-title = Tamaño del reloj (al responder)
settings-clock-scale-desc = Escala tras abrir el panel (50%–120%; al girar se mantiene en 100%)
settings-spin-title = Duración del giro del reloj
settings-spin-desc = De 4 a 10 segundos. Las agujas se frenan suavemente antes de parar.
settings-panel-width-title = Ancho del panel de respuesta
settings-panel-width-desc = Porcentaje de la pantalla que ocupa el panel (del 20 % al 50 %, en pasos del 5 %)
scene-select-title = Elige un mundo
scene-desert-title = Desierto Dorado
scene-desert-desc = Dunas cálidas, palmeras y noches estrelladas
scene-castle-title = Castillo Medieval
scene-castle-desc = Torres de piedra, estandartes y antorchas brillantes
scene-maya_jungle-title = Selva Maya
scene-maya_jungle-desc = Pirámides antiguas, lianas esmeralda y loros coloridos
scene-aquarium-title = Vista de Acuario
scene-aquarium-desc = Peces nadando, corales y el cielo visto tras el cristal
scene-beach-title = Playa Soleada
scene-beach-desc = Olas brillantes del mar, palmeras y arena dorada
scene-mountains-title = Montañas Alpinas
scene-mountains-desc = Picos nevados, valles de pinos y una cabaña acogedora
scene-north_pole-title = Polo Norte
scene-north_pole-desc = Auroras boreales, icebergs brillantes y un iglú luminoso
scene-railway-title = Viaducto Ferroviario
scene-railway-desc = Puente de arcos, tren de vapor antiguo y faroles de estación
scene-sky_harbor-title = Puerto Celeste
scene-sky_harbor-desc = Globos aerostáticos, nubes doradas y reloj de aviación luminoso
scene-japanese_garden-title = Jardín Japonés
scene-japanese_garden-desc = Monte Fuji, estanque con carpas, pétalos de cerezo y faroles
scene-fairy_forest-title = Bosque Mágico
scene-fairy_forest-desc = Reloj de roble, niebla matinal, setas luminosas y chispas
scene-cozy_farm-title = Granja Acogedora
scene-cozy_farm-desc = Molino de viento, campos de trigo dorado y farol del granero
scene-spaceport-title = Puerto Espacial
scene-spaceport-desc = Plataforma de lanzamiento, centro de control, satélite y luces de pista

unit-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}

unit-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}

unit-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

stats-correct-count = { $count ->
    [one] { $count } respuesta correcta
   *[other] { $count } respuestas correctas
}

stats-wrong-count = { $count ->
    [one] { $count } error
   *[other] { $count } errores
}

stats-streak-count = { $count ->
    [one] { $count } seguido
   *[other] { $count } seguidos
}
