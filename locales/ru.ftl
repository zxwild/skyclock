language-name = Русский

app-title = Солнечные часы
question-what-time = Который час?
button-answer = Ответить
button-play = Играть
button-save = Сохранить
button-cancel = Отмена
button-delete = Удалить
button-edit = Изменить
button-back = Назад

period-day = День и вечер
period-night = Ночь и утро

phase-morning = Утро
phase-day = День
phase-evening = Вечер
phase-night = Ночь

time-format-12h = { $time } ({ $period })

roller-hours = Часы
roller-minutes = Минуты
roller-seconds = Секунды
roller-hours-short = час
roller-minutes-short = мин
roller-seconds-short = сек

feedback-correct = Молодец!
correction-title = Правильное время
button-next = Дальше
feedback-level-up = Новый уровень! Этап { $stage }!
feedback-level-down = Потренируемся на этапе { $stage }.

profile-title = Профили игроков
profile-lock-hint = Нажмите на замок, чтобы закрепить уровень игрока. Статистика продолжит обновляться.
profile-create = Новый игрок
profile-edit = Изменить профиль
profile-name-label = Имя
profile-name-suggestions = Алиса, Миша, Соня, Макс, Луна, Лев
profile-avatar-label = Аватар
profile-language-label = Язык
profile-stats-title = Прогресс и статистика

settings-title = Настройки
settings-tab-general = Общие
settings-tab-interface = Интерфейс
settings-tab-graphics = Графика
settings-resolution-title = Разрешение
settings-resolution-desc = Если игра подтормаживает, снизьте разрешение. Картинка станет менее чёткой.
settings-resolution-maximum = Максимальное
settings-resolution-high = Высокое
settings-resolution-medium = Среднее
settings-resolution-low = Низкое
settings-resolution-minimum = Минимальное
settings-fps-title = Счётчик FPS
settings-fps-desc = Показывать текущую частоту кадров в правом верхнем углу.
settings-hints-title = Подсказки
settings-hints-desc = Нажми на светящийся знак «?», чтобы узнать число.
settings-steppers-title = Показывать селекторы «+» и «−»
settings-steppers-desc = Кнопки «−» и «+» на барабанах (если скрыть — видно больше цифр).
settings-clock-scale-title = Размер часов при ответе
settings-clock-scale-desc = Масштаб после сдвига панели (50%–120%; при раскрутке — 100%)
settings-spin-title = Время раскрутки часов
settings-spin-desc = От 4 до 10 секунд. Стрелки плавно замедляются перед остановкой.
settings-panel-width-title = Ширина панели ответа
settings-panel-width-desc = Доля экрана под панель (20%–50%, шаг 5%)
scene-select-title = Выбери мир
scene-desert-title = Золотая пустыня
scene-desert-desc = Тёплые барханы, оазис с пальмами и звёздное небо
scene-castle-title = Средневековый замок
scene-castle-desc = Каменные башни, знамёна на ветру и огни факелов
scene-maya_jungle-title = Джунгли майя
scene-maya_jungle-desc = Древние пирамиды, изумрудные лианы и яркие попугаи
scene-aquarium-title = Вид из аквариума
scene-aquarium-desc = Рыбки, кораллы и солнце с луной за прозрачным стеклом
scene-beach-title = Солнечный пляж
scene-beach-desc = Сверкающие волны океана, пальмы и золотой песок
scene-mountains-title = Горные вершины
scene-mountains-desc = Снежные пики, хвойные долины и уютный горный домик
scene-north_pole-title = Северный полюс
scene-north_pole-desc = Северное сияние, сверкающие айсберги и тёплое иглу
scene-railway-title = Железнодорожный виадук
scene-railway-desc = Арочный мост, старинный паровоз с паром и огни семафоров
scene-sky_harbor-title = Небесная гавань
scene-sky_harbor-desc = Воздушные шары, подсвеченные облака и авиационный циферблат
scene-japanese_garden-title = Японский сад
scene-japanese_garden-desc = Пруд с карпами, лепестки сакуры, пагода и садовые фонари
scene-fairy_forest-title = Волшебный лес
scene-fairy_forest-desc = Дубовые часы, рассветный туман, светящиеся грибы и искры
scene-cozy_farm-title = Уютная ферма
scene-cozy_farm-desc = Ветряная мельница, золотая пшеница, пчёлы и фонарь у амбара
scene-spaceport-title = Футуристический космодром
scene-spaceport-desc = Стартовая площадка, центр управления, спутник и огни полосы

unit-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
   *[many] { $count } часов
}

unit-minutes = { $count ->
    [one] { $count } минута
    [few] { $count } минуты
   *[many] { $count } минут
}

unit-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
   *[many] { $count } секунд
}

stats-correct-count = { $count ->
    [one] { $count } правильный ответ
    [few] { $count } правильных ответа
   *[many] { $count } правильных ответов
}

stats-wrong-count = { $count ->
    [one] { $count } ошибка
    [few] { $count } ошибки
   *[many] { $count } ошибок
}

stats-streak-count = { $count ->
    [one] { $count } ответ подряд
    [few] { $count } ответа подряд
   *[many] { $count } ответов подряд
}
