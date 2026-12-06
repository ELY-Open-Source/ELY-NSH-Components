//! Built-in screen-reader text, from the writer (verbatim).

pub const CLOSE: &str = "Close";
pub const COPY: &str = "Copy";
pub const COPIED: &str = "Copied";
pub const MORE: &str = "More actions";
pub const HOLD: &str = "Press and hold";
pub const BUSY: &str = "Working";
pub const SHOW_PASSWORD: &str = "Show password";
pub const HIDE_PASSWORD: &str = "Hide password";
pub const CLEAR: &str = "Clear";
pub const REMOVE_TAG: &str = "Remove {tag}";
pub const ADD: &str = "Add";
pub const REMOVE: &str = "Remove";
pub const CONFIRM: &str = "Confirm";
pub const OPEN: &str = "Open";
pub const PLAY: &str = "Play";
pub const PAUSE: &str = "Pause";
pub const STOP: &str = "Stop";
pub const RECORD: &str = "Record";
pub const SEARCH: &str = "Search";
pub const SHOW: &str = "Show";
pub const HIDE: &str = "Hide";
pub const NO_MATCH: &str = "No match";
pub const SEARCH_OPTIONS: &str = "Search options";
pub const SELECTED_COUNT: &str = "{n} selected";
pub const REMOVE_ITEM: &str = "Remove {item}";
pub const TRANSFER_ADD: &str = "Add to chosen";
pub const TRANSFER_REMOVE: &str = "Remove from chosen";
pub const BACK: &str = "Back";
pub const NONE: &str = "None";
pub const SWITCH_ON: &str = "On";
pub const SWITCH_OFF: &str = "Off";
pub const SLIDER_START: &str = "Start";
pub const SLIDER_END: &str = "End";
pub const RATING_CELL: &str = "{n} of {count}";
pub const RELATIVE_NOW: &str = "Now";
pub const RELATIVE_SECONDS_AGO: &str = "{n} sec ago";
pub const RELATIVE_MINUTES_AGO: &str = "{n} min ago";
pub const RELATIVE_HOURS_AGO: &str = "{n} h ago";
pub const RELATIVE_DAYS_AGO: &str = "{n} d ago";
pub const RELATIVE_IN_SECONDS: &str = "in {n} sec";
pub const RELATIVE_IN_MINUTES: &str = "in {n} min";
pub const RELATIVE_IN_HOURS: &str = "in {n} h";
pub const RELATIVE_IN_DAYS: &str = "in {n} d";
pub const CODE_COPY: &str = "Copy code";
pub const LOADING: &str = "Loading";
pub const DISMISS: &str = "Dismiss";
pub const STATUS_ACTIVE: &str = "Active";
pub const STATUS_IDLE: &str = "Idle";
pub const STATUS_OFF: &str = "Off";
pub const STATUS_ERROR: &str = "Error";
pub const INDICATOR_COUNT: &str = "{n} new items";
pub const CHEVRON_LEFT: &str = "Previous";
pub const CHEVRON_RIGHT: &str = "Next";
pub const NAV_BREADCRUMB: &str = "Breadcrumb";
pub const NAV_PREVIOUS_PAGE: &str = "Previous page";
pub const NAV_NEXT_PAGE: &str = "Next page";
pub const NAV_PAGE: &str = "Page {n}";
pub const NAV_PAGINATION: &str = "Pagination";
pub const NAV_BACK: &str = "Back";
pub const NAV_STEP: &str = "Step {n} of {count}";
pub const NAV_PAGE_DOT: &str = "Page {n} of {count}";
pub const FORM_REQUIRED: &str = "Required";
pub const FORM_INVALID_EMAIL: &str = "Enter a valid email address";
pub const FORM_SUMMARY: &str = "Fields with errors: {n}";
pub const WIZARD_NEXT: &str = "Next";
pub const WIZARD_FINISH: &str = "Finish";
pub const ADDRESS_LINE1: &str = "Address line 1";
pub const ADDRESS_LINE2: &str = "Address line 2";
pub const ADDRESS_CITY: &str = "City";
pub const ADDRESS_REGION: &str = "State or region";
pub const ADDRESS_POSTAL_CODE: &str = "Postal code";
pub const ADDRESS_COUNTRY: &str = "Country";
pub const LOGIN_EMAIL: &str = "Email";
pub const LOGIN_PASSWORD: &str = "Password";
pub const LOGIN_SUBMIT: &str = "Log in";
pub const LOGIN_FORGOT: &str = "Forgot password";
pub const SIGNUP_NAME: &str = "Name";
pub const SIGNUP_EMAIL: &str = "Email";
pub const SIGNUP_PASSWORD: &str = "Password";
pub const SIGNUP_CONFIRM: &str = "Confirm password";
pub const SIGNUP_SUBMIT: &str = "Create account";
pub const SIGNUP_MISMATCH: &str = "Passwords do not match";
pub const CARD_NUMBER: &str = "Card number";
pub const CARD_NAME: &str = "Name on card";
pub const CARD_EXPIRY: &str = "Expiry";
pub const CARD_CVC: &str = "CVC";
pub const CARD_SUBMIT: &str = "Save card";
pub const CARD_INVALID_NUMBER: &str = "Card number is not valid";
pub const CARD_INVALID_EXPIRY: &str = "Expiry date is not valid";
pub const CARD_INVALID_CVC: &str = "Security code is not valid";
pub const SEARCH_SUBMIT: &str = "Search";
pub const FILTER_CLEAR: &str = "Clear";
pub const FILTER_APPLY: &str = "Apply";
pub const FILTER_RESET: &str = "Reset";
pub const SORT_LABEL: &str = "Sort";
pub const QUERY_ADD: &str = "Add condition";
pub const QUERY_REMOVE: &str = "Remove condition";
pub const QUERY_FIELD: &str = "Field";
pub const QUERY_OPERATOR: &str = "Operator";
pub const QUERY_VALUE: &str = "Value";
pub const QUERY_MATCH_ALL: &str = "Match all";
pub const QUERY_MATCH_ANY: &str = "Match any";
pub const QUERY_OP_EQUALS: &str = "Equals";
pub const QUERY_OP_NOT_EQUALS: &str = "Not equals";
pub const QUERY_OP_CONTAINS: &str = "Contains";
pub const QUERY_OP_GREATER: &str = "Greater than";
pub const QUERY_OP_LESS: &str = "Less than";
pub const KV_KEY: &str = "Key";
pub const KV_VALUE: &str = "Value";
pub const KV_ADD: &str = "Add pair";
pub const KV_REMOVE: &str = "Remove {item}";
pub const LIST_ADD: &str = "Add entry";
pub const LIST_REMOVE: &str = "Remove {item}";
pub const SIGNATURE_LABEL: &str = "Signature area";
pub const SIGNATURE_CLEAR: &str = "Clear";
pub const CONSENT_ACCEPT: &str = "Accept";
pub const CONSENT_DECLINE: &str = "Decline";
pub const FORM_SUBMIT: &str = "Submit";
pub const ADDRESS_SUBMIT: &str = "Save address";
pub const TABLE_TOTAL: &str = "Total";
pub const TABLE_EDIT_CELL: &str = "Edit {column}, row {row}";
pub const KANBAN_MOVE_LEFT: &str = "Move left";
pub const KANBAN_MOVE_RIGHT: &str = "Move right";
pub const KANBAN_MOVED: &str = "Moved {card} to {column}";
pub const FEED_LOAD_MORE: &str = "Load more";
pub const FEED_LOADING: &str = "Loading";
pub const STAT_UP: &str = "Up {n}";
pub const STAT_DOWN: &str = "Down {n}";
pub const STAT_FLAT: &str = "Flat {n}";
pub const COMPARE_YES: &str = "Included";
pub const COMPARE_NO: &str = "Not included";
pub const DIFF_ADDED: &str = "Added";
pub const DIFF_REMOVED: &str = "Removed";
pub const JSON_INVALID: &str = "Invalid JSON at line {line}, column {column}";
pub const JSON_ITEMS: &str = "{n} items";
pub const JSON_KEYS: &str = "{n} keys";
pub const LOG_DEBUG: &str = "dbg";
pub const LOG_INFO: &str = "inf";
pub const LOG_WARN: &str = "wrn";
pub const LOG_ERROR: &str = "err";
pub const LOG_LATEST: &str = "Jump to latest";
pub const COMPARISON_MISSING: &str = "{feature} has {n} of {total} values";
pub const GANTT_BAR: &str = "{task}, day {start} to {end}";
pub const GANTT_INVALID: &str = "Invalid days for {task}: {start} to {end} of {days}";
pub const GANTT_TODAY_INVALID: &str = "Today {today} is past day {days}";
pub const GANTT_TOO_LONG: &str = "Chart spans {days} days, limit {max}";
pub const GANTT_DAY: &str = "D{n}";

pub const CALENDAR_PREVIOUS: &str = "Previous month";
pub const CALENDAR_NEXT: &str = "Next month";
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
pub const DATE_PICKER_PLACEHOLDER: &str = "Select date";
pub const DATE_RANGE_PLACEHOLDER: &str = "Select dates";
pub const DATE_TIME_PLACEHOLDER: &str = "Select date and time";
pub const DATE_TIME_TIME: &str = "Time";
pub const MONTH_PICKER_PREVIOUS: &str = "Previous year";
pub const MONTH_PICKER_NEXT: &str = "Next year";
pub const YEAR_PICKER_PREVIOUS: &str = "Previous years";
pub const YEAR_PICKER_NEXT: &str = "Next years";
pub const WEEK_VIEW_EVENT: &str = "{title}, {day}, {start} to {end}";
pub const WEEK_VIEW_NOW: &str = "Now";
pub const SCHEDULE_INVALID: &str = "Events without a valid time span: {n}";
pub const AGENDA_EMPTY: &str = "No events";
pub const AGENDA_TODAY: &str = "Today";
pub const AGENDA_EVENT: &str = "{start}, {title}";
pub const TIMEZONE_LABEL: &str = "Timezone";
pub const COUNTDOWN_DAYS: &str = "Days";
pub const COUNTDOWN_HOURS: &str = "Hours";
pub const COUNTDOWN_MINUTES: &str = "Min";
pub const COUNTDOWN_SECONDS: &str = "Sec";
pub const COUNTDOWN_LEFT: &str = "Days {d}, hours {h}, minutes {m}, seconds {s}";
pub const COUNTDOWN_DONE: &str = "Time is up";

pub const WEEK_VIEW_BAD_START: &str = "Start date {start} is not a valid date";
pub const WEEK_VIEW_BAD_HOURS: &str = "Hours {first} to {last} are not valid";
