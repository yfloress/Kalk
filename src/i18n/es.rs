// Kalk — your academic dashboard in the terminal.
// Copyright (C) 2026  yfloress
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as
// published by the Free Software Foundation, either version 3 of the
// License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/agpl-3.0.html>.
//

//! Spanish translation table.

use super::Messages;

/// Spanish messages.
pub const ES: Messages = Messages {
    search_title: "Buscar",
    search_query: "Buscar nombres",
    search_empty: "Sin coincidencias. Prueba con menos letras.",
    search_open: "Buscar ramo o evaluación",
    // Panel titles
    courses: "Ramos",

    // Course panel
    empty_courses: "Empieza con tu primer ramo",
    empty_courses_detail: "Desde una plantilla, desde cero o con IA",
    empty_categories: "Este ramo aún no tiene categorías",
    no_grades_yet: "Sin notas aún",
    passed: "APROBADO",
    failed: "REPROBADO",
    current: "Actual",
    need: "Necesitas",
    cannot_pass: "No puedes aprobar",
    no_evaluations: "Sin evaluaciones",

    // Weight validation
    weights_ok: "OK",
    header_weights: "Pesos",
    weights_warning: "Solo",
    weights_error: "Err:",
    no_categories: "Sin categorías",

    // Footer / Keybindings
    quit: "Salir",
    new: "Nuevo Ramo",
    new_category: "Nueva Categoría",
    new_eval: "Nueva Evaluación",
    edit: "Editar",
    delete: "Eliminar",
    save_as_template: "Guardar Plantilla",
    balance: "Equilibrar Pesos",
    yank: "Copiar",
    paste: "Pegar",
    bulk_add: "Crear Varias",
    select: "Seleccionar",
    confirm: "Confirmar",
    cancel: "Cancelar",
    next_field: "Siguiente campo",
    change_language: "Idioma",
    enter_global: "Ingresar Nota Global",
    jump_first_last: "Primero / Último",

    // Popups
    select_course_template: "Seleccionar Plantilla",
    new_course: "Nuevo Ramo",
    edit_course: "Editar Ramo",
    new_category_title: "Nueva Categoría",
    edit_category: "Editar Categoría",
    new_evaluation: "Nueva Evaluación",
    edit_evaluation: "Editar Evaluación",
    confirm_delete: "Confirmar Eliminación",
    delete_course_question: "¿Eliminar este ramo?",
    delete_category_question: "¿Eliminar esta categoría?",
    delete_evaluation_question: "¿Eliminar esta evaluación?",
    delete_course_warning: "Se perderán todas las categorías y evaluaciones.",
    delete_category_warning: "Se perderán todas las evaluaciones de esta categoría.",
    delete_evaluation_warning: "Puedes deshacerlo después.",
    save_as_template_title: "Guardar como Plantilla",
    delete_template: "Eliminar Plantilla",
    delete_template_question: "¿Eliminar",
    action_cannot_be_undone: "Esta acción no se puede deshacer.",
    select_language: "Seleccionar Idioma",
    bulk_add_title: "Agregar Evaluaciones en Lote",
    bulk_add_hint: "Crea Nombre 1, Nombre 2, ... Nombre N",
    bulk_add_count: "Cantidad",

    // Form labels
    name: "Nombre",
    passing_grade: "Nota de Aprobación (0-100)",
    weight: "Peso % (ej: 80)",
    grade: "Nota (0-100)",
    template_name: "Nombre de Plantilla",
    description: "Descripción",
    current_total: "Total actual",
    will_save_categories: "Guardará categorías de",
    need_to_pass: "Para aprobar",

    // Template category names
    tpl_exam: "Certamen",
    tpl_quiz: "Control",
    tpl_homework: "Tarea",
    tpl_lab: "Lab",
    tpl_project: "Proyecto",
    tpl_assessment: "Evaluación",

    // Template names and descriptions
    tpl_exam_quiz_80_20: "Certámenes + Controles (80/20)",
    tpl_exam_quiz_80_20_desc: "3 Certámenes (80%) + 3 Controles (20%)",
    tpl_exam_quiz_70_30: "Certámenes + Controles (70/30)",
    tpl_exam_quiz_70_30_desc: "3 Certámenes (70%) + 3 Controles (30%)",
    tpl_exam_homework_quiz: "Certámenes + Tareas + Controles",
    tpl_exam_homework_quiz_desc: "3 Certámenes (60%) + 4 Tareas (25%) + 3 Controles (15%)",
    tpl_exam_labs: "Certámenes + Labs",
    tpl_exam_labs_desc: "3 Certámenes (70%) + 6 Labs (30%)",
    tpl_project_exams: "Proyecto + Certámenes",
    tpl_project_exams_desc: "Proyecto (40%) + 2 Certámenes (60%)",
    tpl_exams_only: "Solo Certámenes",
    tpl_exams_only_desc: "3 Certámenes (100%)",
    tpl_continuous: "Evaluación Continua",
    tpl_continuous_desc: "10 Evaluaciones semanales (100%)",
    tpl_custom: "Personalizado (Vacío)",
    tpl_custom_desc: "Empieza sin categorías - añade las tuyas",

    // Status messages
    save_error: "Error: No se pudieron guardar los datos",
    save_template_error: "Error: No se pudieron guardar las plantillas",
    config_save_error: "Error: No se pudo guardar la configuración",
    load_error: "Error: no se pudo leer data.json.",
    load_error_newer: "Error: data.json viene de un Kalk más nuevo; actualiza Kalk.",
    load_error_copied_to: "Se guardó una copia en",
    save_blocked: "No se guardará nada en esta sesión, para proteger el data.json existente.",
    load_template_error: "Advertencia: No se pudieron cargar plantillas",
    config_load_warning: "Advertencia: No se pudo cargar configuración, usando valores por defecto",

    // Misc
    unknown: "Desconocido",
    empty_template_desc: "Plantilla vacía",
    template_suffix: "Plantilla",

    // Category rules labels
    advanced_rules: "Reglas Avanzadas",
    advanced_rules_show: "Mostrar reglas",
    advanced_rules_hide: "Ocultar reglas",
    drop_lowest: "Eliminar Peores",
    averaging_method: "Método de Promedio",
    averaging_arithmetic: "Aritmético",
    averaging_geometric: "Geométrico",
    minimum_average: "Promedio Mínimo",
    on_minimum_not_met: "Si No Se Cumple",
    action_final_equals_avg: "Final = Prom. Categoría",
    action_requires_global: "Requiere Global",
    action_fail_course: "Reprobar Ramo",
    minimum_per_evaluation: "Min. Por Eval",
    minimum_one_eval: "Min. Una Eval ≥",
    cap_final_grade: "Techo Nota Final",
    round_before_weighting: "Redondear Categ.",
    weighted_evaluations: "Pesos por Eval",
    eval_weight: "Peso Eval %",
    yes: "Si",
    no: "No",

    // Field help descriptions
    help_toggle: "Ayuda",
    help_name: "Etiqueta de la categoría (ej: Certámenes, Controles, Labs).",
    help_weight: "Cuánto vale esta categoría en la nota final (0-100%).",
    help_drop_lowest: "Descarta las N peores notas antes de promediar. 0 = no eliminar.",
    help_averaging_method: "Aritmético = promedio normal. Geométrico = promedio con raíz del producto (usado en calificación multiplicativa).",
    help_on_min_not_met: "Qué pasa si no se alcanza el promedio mínimo. Final=Prom significa que la nota del ramo es el promedio de esta categoría. Requiere Global significa que debes dar examen global. Reprobar Ramo significa que el ramo se reprueba automáticamente.",
    help_minimum_average: "Nota mínima promedio requerida en esta categoría (ej: 55). Dejar vacío si no aplica.",
    help_min_per_eval: "Nota mínima requerida en cada evaluación individual. Dejar vacío si no aplica.",
    help_min_one_eval: "Al menos una evaluación calificada debe alcanzar esta nota (ej: 50). Si ninguna la alcanza, se activa la acción 'Si No Se Cumple'. Dejar vacío si no aplica.",
    help_cap_final_grade: "Techo que la nota final del ramo no puede superar. Se aplica cuando una acción 'Si No Se Cumple' es 'Topa la nota final'. Dejar vacío si no aplica.",
    help_round_before_weighting: "Redondea el promedio de la categoria antes de aplicar el peso. Util cuando la universidad redondea por categoria.",
    help_weighted_evaluations: "Cuando esta activado, cada evaluacion tiene su propio peso (deben sumar 100%). Util cuando una categoria tiene sub-componentes con distinto peso (ej. informe 40%, presentacion 60%).",
    help_passing_grade: "Nota minima para aprobar el ramo (0-100). Por defecto es 55. Las notas se redondean: 54.5 sube a 55 (aprueba).",
    help_global_policy: "El global reemplaza la peor nota de la categoría que reprueba. Todo se recalcula. La nota puede subir o bajar.",
    help_global_weights: "Final = nota semestral * P1 + nota global * P2. Deben sumar 100 (ej: 70 + 30).",
    help_global_eligibility: "Nota mínima requerida para poder dar el global. Dejar vacío si no hay restricción (cualquiera puede darlo).",

    // Status indicators for rules
    rules_active: "Reglas",
    minimum_not_met: "bajo mínimo",
    grade_capped_by: "limitado por",
    dropped: "eliminada",
    eval_below_min: "Bajo min",
    eval_weights_ok: "Pesos eval: 100%",
    eval_weights_warning: "Pesos eval: solo",
    eval_weights_error: "Pesos eval err:",

    // Global exam
    global_exam: "Examen Global",
    global_policy: "Examen Global",
    global_policy_none: "Sin Global",
    global_policy_weighted: "Ponderado",
    global_policy_replaces: "Reemplaza Peor Nota",
    global_semester_weight: "Peso Semestral % (ej: 70)",
    global_exam_weight: "Peso Global % (ej: 30)",
    global_min_grade: "Nota Min. para Global",
    global_grade: "Nota Global",
    global_result: "Despues del global",
    global_no_policy: "Sin global disponible",

    // Settings
    settings: "Ajustes",
    settings_nerd_fonts: "Iconos Nerd Font",
    settings_nerd_fonts_desc: "Usar glifos Nerd Font (requiere fuente parcheada)",
    settings_language: "Idioma",
    settings_language_desc: "Elige el idioma de toda la interfaz de Kalk.",
    settings_animations: "Animaciones",
    settings_animations_desc: "Anima los cambios de nota, los diálogos y las pantallas.",
    settings_mouse_scroll: "Rueda del Mouse",
    settings_mouse_scroll_desc: "Desplaza las listas con la rueda del mouse; la captura bloquea la selección de texto de la terminal.",
    enabled: "Activado",
    disabled: "Desactivado",
    toggle: "Alternar",
    yanked_eval: "Evaluación copiada",
    pasted_eval: "Evaluación pegada",
    no_eval_to_yank: "No hay evaluación para copiar",
    no_eval_in_clipboard: "Nada para pegar (copia primero con y)",
    bulk_added_evals: "evaluaciones agregadas",

    // Undo / redo
    undo: "Deshacer",
    redo: "Rehacer",
    undo_done: "Deshecho",
    redo_done: "Rehecho",
    nothing_to_undo: "Nada que deshacer",
    nothing_to_redo: "Nada que rehacer",

    // Delete impact
    eval_singular: "evaluación",
    eval_plural: "evaluaciones",
    category_singular: "categoría",
    category_plural: "categorías",

    // Help overlay
    help_title: "Atajos de Teclado",
    help_close_hint: "Cerrar",
    help_open: "Ayuda",
    help_group_global: "Global",
    help_group_navigation: "Navegación",
    help_group_editing: "Edición",
    help_group_actions: "Acciones",
    help_group_view: "Vista y Ajustes",
    help_cycle_focus: "Cambiar panel",
    help_focus_lr: "Panel izq. / der.",
    help_move_updown: "Mover arriba / abajo",
    help_close_popup: "Cerrar popup / cancelar",
    help_new_generic: "Nuevo ramo, o evaluación en la categoría",
    help_edit_selected: "Editar selección",
    help_quick_grade: "Escribir una nota directamente",
    help_delete_selected: "Eliminar selección",

    // AI import wizard
    tpl_ai: "Crear con IA",
    tpl_ai_desc: "Genera el ramo desde un PDF/imagen del programa vía ChatGPT, Claude, etc.",
    import_step1_title: "Paso 1 de 3 — Copiar el prompt para la IA",
    import_step1_hint: "Copia este prompt y pégalo en la IA junto al PDF o imagen del programa. La IA devolverá un JSON que pegarás en el paso 2.",
    import_step1_copy: "Copiar",
    import_step1_copied: "Copiado al portapapeles",
    import_step1_next: "Continuar",
    import_step1_fullscreen: "Pantalla completa",
    import_step1_fullscreen_exit: "Atrás",
    import_step2_title: "Paso 2 de 3 — Pegar la respuesta de la IA",
    import_validate: "Revisar JSON",
    import_step2_hint: "Pega JSON aquí o arrastra un archivo de ramo compartido. Puedes corregir errores antes de revisarlo.",
    import_step2_back: "Atrás",
    import_step3_title: "Paso 3 de 3 — Confirmar importación",
    import_step3_total_weight: "Peso total",
    import_step3_evaluations: "evaluaciones",
    import_step3_save_as_template: "Guardar plantilla",
    import_step3_confirm: "Importar",
    import_warning_weight_not_100: "Los pesos de las categorías no suman 100%",
    import_err_invalid_json: "JSON inválido",
    import_err_schema_version: "Versión de schema no soportada:",
    import_err_empty_name: "El nombre del ramo es obligatorio",
    import_err_no_categories: "Se requiere al menos una categoría",
    import_err_unsupported_scale: "Kalk sólo trabaja en escala 0-100; pide a la IA que convierta las notas. Nota de aprobación recibida",
    import_imported_ok: "Ramo importado",
    import_saved_template: "Guardado como plantilla de usuario",
    import_copy_suffix: "copia",
    import_renamed_to: "Renombrado a",
    import_prompt: r#"Estás ayudando a un estudiante a importar el programa de un ramo a Kalk, un gestor de notas que calcula qué necesita para aprobar.

El estudiante adjuntará un PDF, una imagen o el texto del programa. Léelo completo, incluidas las notas al pie y los reglamentos: las reglas que reprueban suelen estar ahí. Extrae cómo se calcula la nota final.

Responde EXCLUSIVAMENTE con un objeto JSON con esta forma:

{
  "schema_version": 1,
  "name": "<nombre del ramo>",
  "passing_grade": <0..100, default 55>,
  "credits": <entero o null>,
  "attendance": {
    "required_percent": <0..100 o null>,
    "if_not_met": "<warn_only | fails_course>"
  },
  "global_exam": {
    "policy": "<none | weighted | replaces_worst>",
    "semester_weight": <0..1 si policy es weighted, si no null>,
    "global_weight":   <0..1 si policy es weighted, si no null>,
    "replaces_in_category": "<nombre de categoría si policy es replaces_worst>" | null,
    "min_grade":       <0..100 o null>,
    "only_if_category_below": { "category": "<nombre de categoría>", "below_average": <0..100> } | null,
    "cap_if_passed": <0..100 o null>,
    "cap_if_failed": <0..100 o null>
  },
  "categories": [
    {
      "name": "<nombre de la categoría>",
      "weight": <0..100, porcentaje de la nota final>,
      "drop_lowest": <entero, default 0>,
      "minimum_average": <0..100 o null>,
      "minimum_per_evaluation": <0..100 o null>,
      "minimum_one_eval": <0..100 o null>,
      "on_minimum_not_met":          "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "on_min_per_eval_not_met":     "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "on_min_one_eval_not_met":     "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "cap_final_grade": <0..100 o null>,
      "requires_categories": ["<nombre de categoría>", ...],
      "weighted_evaluations": <true | false>,
      "averaging_method": "<arithmetic | geometric>",
      "round_before_weighting": <true | false>,
      "evaluations": [
        { "name": "<nombre>", "grade": <0..100 o null>, "weight": <0..100 o null> }
      ]
    }
  ],
  "notes": ["<aviso para el estudiante>", ...]
}

SALIDA
- Sólo el JSON: sin code fences, comentarios ni texto antes o después.
- Los números van sin comillas, sin "%" y con punto decimal: 62.5.
- Usa null para lo que el programa no diga. Nunca adivines en silencio: si
  tuviste que suponer algo, dilo en "notes".
- Mantén los nombres en el idioma del programa. Cuando un campo nombre una
  categoría, escríbela idéntica a su "name".
- No agregues campos: todo lo que esté fuera de este esquema se descarta.

ESCALA
- En Kalk todo va de 0 a 100. Si el programa usa otra escala, convierte TODAS
  las notas que menciona: la de aprobación, los mínimos, los topes y los
  umbrales. No conviertas los pesos ni la asistencia.
  * De 1-7 a 0-100: (nota - 1) / 6 * 100. Así 4.0 es 50, 5.5 es 75 y un
    mínimo de 3.5 es 41.67.
  * De 0-10: multiplica por 10. De 0-20: multiplica por 5.
  * Con letras no hay conversión fiel: usa 55 en "passing_grade", deja las
    notas en null y avísalo en "notes".
- "passing_grade" es 55 si el programa no dice con cuánto se aprueba.
- "grade" es la nota que el estudiante ya obtuvo. Casi siempre es null.

CATEGORÍAS Y PESOS
- Una categoría agrupa evaluaciones que comparten peso y reglas: "Certámenes"
  70%, "Controles" 30%. Los pesos de las categorías suman 100.
- Si todas las evaluaciones de una categoría pesan lo mismo,
  "weighted_evaluations" es false y cada "weight" es null.
- Si pesan distinto, "weighted_evaluations" es true y cada "weight" es el
  porcentaje DENTRO de la categoría. Suman 100 entre ellas.
- Muchos programas dan el peso de cada evaluación sobre el ramo. Conviértelo:
  "C1 20%, C2 20%, C3 30%, Proyecto 30%" es la categoría "Certámenes" con peso
  70 y evaluaciones de 28.57, 28.57 y 42.86, más "Proyecto" con peso 30.
- Si hay grupos dentro de grupos, multiplica: "Cátedra 80% (certámenes 75%,
  controles 25%), Laboratorio 20%" son Certámenes 60, Controles 20 y
  Laboratorio 20.
- Si el programa dice cuántas evaluaciones hay, créalas todas: "C1", "C2",
  "Control 1", "Lab 1". Si no lo dice, deja "evaluations" en [] y avísalo.
- Si los pesos del programa no suman 100, cópialos como están y avísalo.
- "drop_lowest": cuántas de las peores notas se eliminan. No funciona junto con
  "weighted_evaluations".
- "averaging_method": "geometric" sólo si el programa pide media geométrica.
- "round_before_weighting": true si el promedio de la categoría se redondea a
  entero antes de aplicar su peso.

MÍNIMOS
Un mínimo es algo que hay que cumplir aparte del promedio. Hay tres, y cada uno
lleva su consecuencia:
- "minimum_average" con "on_minimum_not_met": el promedio de la categoría.
- "minimum_per_evaluation" con "on_min_per_eval_not_met": CADA evaluación.
- "minimum_one_eval" con "on_min_one_eval_not_met": AL MENOS UNA evaluación.

El mínimo se cumple al igualarlo. "Si el promedio es 50 o menos" se incumple con
50, así que el mínimo es 51.

En Kalk, incumplir un mínimo siempre reprueba, salvo que se pueda rendir el
global. La consecuencia dice con qué nota:
- "final_equals_average": la nota final es el promedio de esa categoría.
- "cap_final_grade": la nota final es la calculada, pero no supera el valor del
  campo "cap_final_grade", que es obligatorio en este caso.
- "requires_global": tiene que rendir el examen global.
- "fail_course": reprueba con nota 0.

Cómo elegir, con aprobación en 55:
- "Si certámenes promedia menos de 45, la nota final será ese promedio":
  minimum_average 45, on_minimum_not_met "final_equals_average".
- "Quien no cumpla reprueba con 54", o "reprueba" sin decir la nota:
  "cap_final_grade", con cap_final_grade en 54, un punto bajo la aprobación.
- "Debe promediar 50 o rendir el global": "requires_global".
- "Reprueba con nota mínima" o "con 0": "fail_course".
Si no hay mínimo, deja su valor en null y su consecuencia en
"final_equals_average": sin mínimo no tiene efecto.

EXAMEN GLOBAL
Es el que rinde sólo quien no aprobó con sus notas del semestre: global,
recuperativo, de repetición. Un examen que rinden todos NO va aquí: es una
categoría más, con su peso.
- "policy":
  * "none": no hay.
  * "weighted": nota final = semestre * semester_weight + global * global_weight.
    Van en fracciones que suman 1: 0.7 y 0.3.
  * "replaces_worst": reemplaza la peor nota de la categoría que indique
    "replaces_in_category".
- "min_grade": nota del semestre necesaria para tener derecho a rendirlo.
- "only_if_category_below": sólo pueden rendirlo quienes promedien menos de
  "below_average" en esa categoría.
- "cap_if_passed" y "cap_if_failed": nota máxima del ramo al aprobar o reprobar
  ese examen. "Quien apruebe el recuperativo queda con 55" es cap_if_passed 55.
- Si hay eximición ("quien tenga 70 o más no rinde el examen"), el examen es una
  categoría normal y la eximición va en "notes".

OTROS DATOS
- "credits": créditos del ramo (SCT, ECTS o los que use la universidad), en entero.
- "required_percent": asistencia mínima. "if_not_met" es "fails_course" si no
  cumplirla reprueba, y "warn_only" si sólo se menciona.
- "requires_categories": categorías que hay que completar antes de rendir ésta.
  No cambia ninguna nota: Kalk sólo lo muestra.

LO QUE NO CABE
Si una regla no se puede expresar, usa la opción más cercana que no sea más
optimista que la regla real, y explícala en "notes" en una frase. Van ahí las
décimas, las eximiciones, las evaluaciones recuperativas y todo lo que hayas
supuesto. Si no hay nada que avisar, "notes" es [].

ANTES DE RESPONDER, REVISA
1. Los pesos de las categorías suman 100.
2. Donde "weighted_evaluations" es true, los pesos de sus evaluaciones suman 100.
3. Cada mínimo tiene la consecuencia que dice el programa, y toda consecuencia
   "cap_final_grade" tiene su valor.
4. Toda nota, mínimo y tope está en escala 0-100.
5. Lo que supusiste o no cupo está en "notes".

EJEMPLO 1. "Tres certámenes (70%) y controles (30%), eliminando el peor. Quien no apruebe puede rendir un global que vale 30%."
{"schema_version":1,"name":"Cálculo 1","passing_grade":55,"credits":5,"attendance":{"required_percent":null,"if_not_met":"warn_only"},"global_exam":{"policy":"weighted","semester_weight":0.7,"global_weight":0.3,"replaces_in_category":null,"min_grade":null,"only_if_category_below":null,"cap_if_passed":null,"cap_if_failed":null},"categories":[{"name":"Certámenes","weight":70,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"C1","grade":null,"weight":null},{"name":"C2","grade":null,"weight":null},{"name":"C3","grade":null,"weight":null}]},{"name":"Controles","weight":30,"drop_lowest":1,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[]}],"notes":["El programa no dice cuántos controles hay: agrégalos en Kalk."]}

EJEMPLO 2. Un ramo con las reglas difíciles. Cada mínimo viaja con su consecuencia.
{"schema_version":1,"name":"Laboratorio de Comunicaciones","passing_grade":55,"credits":3,"attendance":{"required_percent":85,"if_not_met":"fails_course"},"global_exam":{"policy":"weighted","semester_weight":0.7,"global_weight":0.3,"replaces_in_category":null,"min_grade":40,"only_if_category_below":{"category":"Informes","below_average":60},"cap_if_passed":55,"cap_if_failed":54},"categories":[{"name":"Informes","weight":60,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":40,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"requires_global","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":true,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"Informe 1","grade":72,"weight":20},{"name":"Informe 2","grade":null,"weight":40},{"name":"Informe 3","grade":null,"weight":40}]},{"name":"Controles","weight":40,"drop_lowest":0,"minimum_average":51,"minimum_per_evaluation":null,"minimum_one_eval":60,"on_minimum_not_met":"cap_final_grade","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"fail_course","cap_final_grade":54,"requires_categories":["Informes"],"weighted_evaluations":false,"averaging_method":"geometric","round_before_weighting":true,"evaluations":[{"name":"Q1","grade":48,"weight":null},{"name":"Q2","grade":null,"weight":null}]}],"notes":["Las décimas por participación no se pueden representar en Kalk."]}

EJEMPLO 3. Escala 1-7: "Pruebas 60% (P1 25%, P2 35%), taller 40%. Se aprueba con 4,0. Quien promedie menos de 3,5 en pruebas reprueba. El recuperativo reemplaza la peor prueba."
{"schema_version":1,"name":"Física General","passing_grade":50,"credits":null,"attendance":{"required_percent":null,"if_not_met":"warn_only"},"global_exam":{"policy":"replaces_worst","semester_weight":null,"global_weight":null,"replaces_in_category":"Pruebas","min_grade":null,"only_if_category_below":null,"cap_if_passed":null,"cap_if_failed":null},"categories":[{"name":"Pruebas","weight":60,"drop_lowest":0,"minimum_average":41.67,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"cap_final_grade","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":49,"requires_categories":[],"weighted_evaluations":true,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"P1","grade":null,"weight":41.67},{"name":"P2","grade":null,"weight":58.33}]},{"name":"Taller","weight":40,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"Taller","grade":null,"weight":null}]}],"notes":["Notas convertidas de la escala 1-7: el 4,0 equivale a 50.","Supuse que el taller tiene una sola nota."]}
"#,

    // Semesters
    semester_name_prefix: "Semestre",
    unsupported_scale: "Kalk sólo admite la escala 0-100 por ahora. Convierte tus notas (1-7: (n-1)/6*100).",
    name_required: "El nombre no puede quedar vacío.",
    percent_invalid: "Escribe un número de 0 a 100.",
    count_invalid: "Escribe un número entero.",
    bulk_count_invalid: "Ingresa una cantidad de 1 o más.",
    import_requires_first: "Requiere otras categorías antes",
    attendance_title: "Asistencia",
    attendance_total: "Clases realizadas",
    attendance_missed: "Clases faltadas",
    attendance_required: "Mínimo exigido %",
    attendance_if_not_met: "Si no se cumple",
    attendance_warn_only: "Sólo avisar",
    attendance_fails_course: "Reprueba el ramo",
    attendance_untracked: "Sin seguimiento",
    attendance_can_still_miss: "de margen",
    attendance_open: "Asistencia",
    action_cap_final_grade: "Topa la nota final",
    metric_ceiling: "Techo",
    home_start_with: "Empieza por",
    home_all_secured: "Todo asegurado. Respira.",
    home_blank: "Semestre en blanco: todo por ganar.",
    home_decided: "Ya no queda nada en juego.",
    count_secured: "Asegurados",
    count_lost: "Perdidos",
    word_secured: "asegurado",
    in_the_global: "en el global",
    grade_short: "Nota",
    help_jump_category: "Categoría anterior / siguiente",
    eval_minimum: "cada una mín.",
    list_start: "inicio",
    in_the_rest: "en el resto",
    in_the_undefined: "en lo que falta definir",
    in_each_open_and_global: "en cada pendiente y el global",
    not_needed: "no la necesitas",
    with_grade: "Con",
    minimum: "mín.",
    import_notes: "Avisos de la IA",
    global_only_below: "Sólo para quien promedie bajo",
    global_caps: "Nota máxima con el global",
    metric_goal: "Meta",
    path_secured: "Apruebas incluso con ceros",
    effort_on_track: "En camino",
    effort_demanding: "Exigente, pero posible",
    effort_steep: "Muy difícil, aún posible",
    welcome_language_title: "Elige tu idioma",
    welcome_fonts_title: "Iconos Nerd Font",
    welcome_fonts_question: "¿Se ven bien estos iconos?",
    welcome_fonts_hint: "Elige No si ves cuadros o signos de interrogación.",
    welcome_yes: "Sí",
    welcome_no: "No",
    welcome_next: "Continuar",
    welcome_start: "Empezar",
    welcome_back: "Atrás",
    metric_pending_word: "pendientes",
    metric_in_play: "En juego",
    metric_in: "en",
    metric_in_each_open: "en cada pendiente",
    metric_lost: "perdido",
    metric_more: "más",
    semester_manage: "Nuevo / Renombrar / Eliminar",
    home_open: "Inicio",
    metric_evaluations: "evaluaciones",
    metric_trend: "Tendencia",
    credits_label: "Créditos (opcional)",
    course_singular: "ramo",
    course_plural: "ramos",
    semesters: "Semestres",
    semester_new: "Nuevo Semestre",
    semester_rename: "Renombrar",
    semester_delete: "Eliminar Semestre",
    semester_move: "Mover",
    semester_open: "Abrir",
    semester_cannot_delete_last: "No se puede eliminar el único semestre.",
    semester_delete_warning: "Esto elimina el semestre y todo lo que contiene.",
    semester_name_label: "Nombre del semestre",
    home_no_courses: "Aún no hay ramos en este semestre.",
    metric_average: "Promedio",
    metric_average_weighted: "por créditos",
    metric_credits: "Créditos",
    metric_credits_at_risk: "Créditos en riesgo",
    metric_cumulative: "Acumulado",

    backup_export: "Exportar todo",
    backup_import: "Importar todo",
    backup_manage: "Exportar / importar todo (respaldo)",
    backup_path_label: "Archivo de respaldo",
    backup_import_explain: "Escribe o pega la ruta de un archivo kalk-backup, o arrástralo a la terminal. Enter lo lee antes de cambiar nada.",
    backup_read: "Leer archivo",
    backup_replace: "Reemplazar mis datos",
    backup_replace_warning: "Esto reemplaza todos tus semestres actuales. Antes se guarda una copia de tus datos, y Ctrl+Z dentro de un semestre también lo deshace.",
    backup_semesters: "semestres",
    backup_templates: "plantillas",
    backup_exported_to: "Todo exportado a",
    backup_imported: "Importados",
    backup_previous_kept_in: "Tus datos anteriores quedaron en",
    backup_err_not_found: "Error: ese archivo no existe o no se puede leer",
    backup_err_not_a_backup: "Error: ese archivo no es un respaldo de Kalk",
    backup_err_newer: "Error: ese respaldo viene de un Kalk más nuevo; actualiza Kalk",
    backup_err_empty: "Error: ese respaldo no tiene semestres",
    backup_err_no_home: "Error: no se encontró tu carpeta personal",
    backup_err_write: "Error: no se pudo escribir el respaldo",
    backup_err_safety_copy: "Error: no se pudo copiar primero tus datos actuales, así que no se reemplazó nada",
    simulation_badge: "SIMULACIÓN",
    simulation_start: "Simular",
    simulation_exit: "Terminar simulación",
    simulation_started: "Simulación: cambia notas libremente, nada se guarda",
    simulation_ended: "Simulación terminada: tus datos quedaron como estaban",
    simulation_blocks: "Termina primero la simulación: lo que agregues ahora se perdería",
    share_course: "Compartir ramo (sin notas)",
    share_saved_to: "Ramo compartido sin notas, guardado en",
    share_copied: "Ramo copiado al portapapeles sin notas",
    share_err_write: "Error: no se pudo compartir el ramo",
};
