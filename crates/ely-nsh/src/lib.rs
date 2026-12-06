//! ELY NSH Components: an industrial, minimal component library for Native Shell.

#[cfg(test)]
mod acceptance;
mod alias;
mod copy;
pub mod headless;
pub mod omarchy;
pub mod style;

pub use style::{
    action_sheet::{ActionSheet, ActionSheetEvent, ActionSheetProps},
    agenda_view::{AgendaView, AgendaViewEvent, AgendaViewProps},
    alert::{Alert, AlertEvent, AlertProps, AlertVariant, Banner, Notification},
    app_switcher::{AppItem, AppSwitcher, AppSwitcherEvent, AppSwitcherProps},
    aspect_ratio::{AspectRatio, AspectRatioProps},
    avatar::{Avatar, AvatarProps},
    avatar_group::{AvatarGroup, AvatarGroupProps},
    badge::{Badge, BadgeProps, BadgeVariant},
    barcode::{Barcode, BarcodeProps, BarcodeVariant, QrCode},
    breadcrumb::{Breadcrumb, BreadcrumbEvent, BreadcrumbProps},
    button::{
        BackButton, Button, ButtonEvent, ButtonProps, ButtonVariant, KeyCap, LinkButton,
        LoadingButton,
    },
    button_group::{ButtonGroup, ButtonGroupProps, ButtonGroupVariant, GroupAxis, Toolbar},
    calendar::{Calendar, CalendarEvent, CalendarProps, CalendarVariant},
    card::{Card, CardProps, CardVariant, Frame, Panel},
    card_grid::{CardGrid, CardGridEvent, CardGridItem, CardGridProps, CardGridVariant, Masonry},
    cascader::{Cascader, CascaderEvent, CascaderProps, CascaderVariant},
    chart::ChartSeries,
    chart_legend::{ChartLegend, ChartLegendEvent, ChartLegendProps},
    chart_tooltip::{ChartTooltip, ChartTooltipProps},
    checkbox::{Checkbox, CheckboxEvent, CheckboxProps, CheckboxVariant, ToggleChip},
    checkbox_group::{
        CheckCard, CheckboxGroup, CheckboxGroupEvent, CheckboxGroupProps, CheckboxGroupVariant,
        TriStateCheckbox,
    },
    chip_select::{ChipSelect, ChipSelectEvent, ChipSelectProps, ChipSelectVariant},
    code::{Code, CodeProps, CodeVariant, Kbd},
    code_block::{CodeBlock, CodeBlockEvent, CodeBlockProps, CodeBlockVariant},
    combobox::{Combobox, ComboboxEvent, ComboboxProps, ComboboxVariant, MultiSelect},
    command_palette::{
        CommandPalette, CommandPaletteEvent, CommandPaletteProps, CommandPaletteVariant,
        PaletteItem, Spotlight,
    },
    comparison::{Comparison, ComparisonCell, ComparisonProps, ComparisonRow, ComparisonVariant},
    consent_form::{ConsentForm, ConsentFormEvent, ConsentFormProps},
    container::{Container, ContainerProps},
    copy_button::{CopyButton, CopyButtonEvent, CopyButtonProps, CopyButtonVariant},
    countdown::{Countdown, CountdownEvent, CountdownProps},
    counter::{Counter, CounterProps},
    data_table::{
        DataTable, DataTableEvent, DataTableProps, DataTableVariant, EditableTable, VirtualTable,
    },
    date_picker::{
        DatePicker, DatePickerEvent, DatePickerProps, DatePickerVariant, DateRangePicker,
        DateTimePicker,
    },
    description_list::{
        DescriptionItem, DescriptionList, DescriptionListProps, DescriptionListVariant,
    },
    dialog::{
        AlertDialog, Dialog, DialogEvent, DialogProps, DialogVariant, Drawer, FullscreenModal,
        Overlay, Sheet,
    },
    diff_viewer::{DiffViewer, DiffViewerProps, DiffViewerVariant},
    dynamic_field_list::{
        DynamicFieldList, DynamicFieldListEvent, DynamicFieldListProps, DynamicFieldListVariant,
        KeyValueEditor,
    },
    empty_state::{EmptyState, EmptyStateEvent, EmptyStateProps},
    fader::{Fader, FaderEvent, FaderProps, FaderVariant},
    feed::{Feed, FeedEvent, FeedPost, FeedProps, FeedVariant},
    field_set::{FieldSet, FieldSetProps, FieldSetVariant, FormSection},
    filter_bar::{FilterBar, FilterBarEvent, FilterBarProps},
    filter_panel::{FilterPanel, FilterPanelEvent, FilterPanelProps},
    form::{
        AddressForm, Form, FormEvent, FormProps, FormVariant, LoginForm, PaymentCardForm,
        SignupForm,
    },
    form_field::{FormField, FormFieldProps},
    form_wizard::{FormWizard, FormWizardEvent, FormWizardProps},
    funnel_chart::{FunnelChart, FunnelChartProps},
    gantt_chart::{GanttChart, GanttChartProps, GanttTask},
    gauge_chart::{GaugeChart, GaugeChartProps},
    glyph::Glyph,
    grid::{Grid, GridProps},
    heatmap::{Heatmap, HeatmapEvent, HeatmapProps},
    highlight::{Highlight, HighlightProps},
    hold_button::{HoldButton, HoldButtonEvent, HoldButtonProps, HoldButtonVariant},
    icon::{Icon, IconProps},
    icon_button::{
        CloseButton, FloatingActionButton, IconButton, IconButtonEvent, IconButtonProps,
        IconButtonVariant,
    },
    image::{Image, ImageProps, ImageVariant, Thumbnail},
    indicator::{Indicator, IndicatorEvent, IndicatorProps, IndicatorVariant},
    inline_confirm::{InlineConfirm, InlineConfirmEvent, InlineConfirmProps},
    inline_edit::{InlineEdit, InlineEditEvent, InlineEditProps, InlineEditVariant},
    json_viewer::{JsonViewer, JsonViewerEvent, JsonViewerProps},
    kanban::{
        Kanban, KanbanCard, KanbanColumn, KanbanEvent, KanbanMove, KanbanProps, KanbanVariant,
    },
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    lightbox::{Lightbox, LightboxEvent, LightboxImage, LightboxProps},
    line_chart::{
        AreaChart, BarChart, LineChart, LineChartEvent, LineChartProps, LineChartVariant,
        StackedBarChart,
    },
    link::{Anchor, Link, LinkEvent, LinkProps, LinkVariant, SkipLink},
    list::{List, ListEvent, ListItem, ListProps, ListVariant, VirtualList},
    list_box::{ListBox, ListBoxEvent, ListBoxProps, ListBoxVariant},
    log_viewer::{LogLevel, LogLine, LogViewer, LogViewerProps, LogViewerVariant},
    logo::{Logo, LogoProps},
    masked_input::{MaskedInput, MaskedInputEvent, MaskedInputProps, MaskedInputVariant},
    menu::{
        ContextMenu, DropdownMenu, HamburgerMenu, Menu, MenuEntry, MenuEvent, MenuProps,
        MenuVariant,
    },
    menu_bar::{MegaMenu, MenuBar, MenuBarEvent, MenuBarProps, MenuBarVariant},
    menu_item::{MenuItem, MenuItemEvent, MenuItemProps},
    month_picker::{
        MonthPicker, MonthPickerEvent, MonthPickerProps, MonthPickerVariant, YearPicker,
    },
    nav_bar::{NavBar, NavBarAction, NavBarEvent, NavBarProps},
    nav_item::{NavItem, NavItemEvent, NavItemProps, NavItemVariant},
    notification_center::{
        NotificationCenter, NotificationCenterEvent, NotificationCenterProps, NotificationItem,
    },
    number_display::{MonoReadout, NumberDisplay, NumberDisplayProps, NumberDisplayVariant},
    number_field::{
        CurrencyInput, NumberField, NumberFieldEvent, NumberFieldProps, NumberFieldVariant,
        PercentInput, Stepper, UnitInput,
    },
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
    otp_input::{OtpInput, OtpInputEvent, OtpInputProps, OtpInputVariant, PinInput},
    pagination::{Pagination, PaginationEvent, PaginationProps},
    pie_chart::{ChartSlice, DonutChart, PieChart, PieChartEvent, PieChartProps, PieChartVariant},
    pivot_table::{PivotRecord, PivotTable, PivotTableProps, PivotTableVariant},
    popover::{Callout, Coachmark, HoverCard, Popover, PopoverEvent, PopoverProps, PopoverVariant},
    progress::{
        ProgressBar, ProgressBarProps, ProgressBarVariant, ProgressRing, ProgressRingProps,
    },
    property_grid::{
        PropertyChange, PropertyGrid, PropertyGridEvent, PropertyGridProps, PropertyGridVariant,
        PropertyItem, PropertyKind,
    },
    query_builder::{QueryBuilder, QueryBuilderEvent, QueryBuilderProps, QueryMatch},
    radar_chart::{RadarChart, RadarChartEvent, RadarChartProps},
    radio_group::{RadioCard, RadioGroup, RadioGroupEvent, RadioGroupProps, RadioGroupVariant},
    range_chart::{
        BoxGroup, BoxPlot, BoxPlotEvent, BoxPlotProps, BoxPlotVariant, Candle, CandlestickChart,
        Histogram,
    },
    rating::{Rating, RatingEvent, RatingProps, RatingVariant},
    relative_time::{RelativeTime, RelativeTimeProps},
    safe_area::{SafeArea, SafeAreaProps},
    sankey_chart::{SankeyChart, SankeyChartEvent, SankeyChartProps, SankeyFlow},
    scatter_chart::{
        BubbleChart, ChartPoint, ScatterChart, ScatterChartEvent, ScatterChartProps,
        ScatterChartVariant,
    },
    scroll_area::{ScrollArea, ScrollAreaProps, ScrollAreaVariant},
    scrubbable_number::{ScrubbableNumber, ScrubbableNumberEvent, ScrubbableNumberProps},
    search_bar::{SearchBar, SearchBarEvent, SearchBarProps},
    segmented_control::{
        SegmentedControl, SegmentedControlEvent, SegmentedControlProps, SegmentedControlVariant,
    },
    select::{NativeSelect, Select, SelectEvent, SelectProps, SelectVariant},
    side_bar::{
        NavigationRail, SideBar, SideBarEvent, SideBarItem, SideBarProps, SideBarVariant, TabBar,
    },
    signature_pad::{SignaturePad, SignaturePadEvent, SignaturePadProps},
    skeleton::{Skeleton, SkeletonProps, SkeletonVariant},
    slider::{RangeSlider, Slider, SliderEvent, SliderProps, SliderVariant, VerticalSlider},
    sort_menu::{SortMenu, SortMenuEvent, SortMenuProps},
    spacer::{Divider, Spacer, SpacerProps, SpacerVariant},
    sparkline::{Sparkline, SparklineProps},
    spinner::{Spinner, SpinnerProps},
    split_button::{SplitButton, SplitButtonEvent, SplitButtonProps, SplitButtonVariant},
    stack::{Box, Center, HStack, Stack, StackProps, StackVariant, VStack},
    stat_card::{KpiItem, KpiStrip, KpiStripProps, StatCard, StatCardProps, StatCardVariant},
    status_dot::{LedIndicator, Status, StatusDot, StatusDotProps, StatusDotVariant},
    step_indicator::{
        PageDots, StepIndicator, StepIndicatorEvent, StepIndicatorProps, StepIndicatorVariant,
    },
    steps_nav::{StepsNav, StepsNavEvent, StepsNavProps},
    survey_question::{
        SurveyQuestion, SurveyQuestionEvent, SurveyQuestionProps, SurveyQuestionVariant,
    },
    swatch_picker::{
        ColorSwatchPicker, ColorSwatchPickerEvent, ColorSwatchPickerProps,
        ColorSwatchPickerVariant, IconPicker,
    },
    switch::{PowerToggle, RockerSwitch, Switch, SwitchEvent, SwitchProps, SwitchVariant},
    tab::{Tab, TabEvent, TabProps},
    table_of_contents::{TableOfContents, TableOfContentsEvent, TableOfContentsProps, TocItem},
    tabs::{SegmentedNav, Tabs, TabsEvent, TabsItem, TabsProps, TabsVariant},
    tag::{Tag, TagEvent, TagProps, TagVariant},
    tag_input::{TagInput, TagInputEvent, TagInputProps, TagInputVariant},
    text::{Blockquote, Caption, Heading, Label, Text, TextProps, TextVariant, Truncate},
    text_area::{AutoGrowInput, TextArea, TextAreaEvent, TextAreaProps, TextAreaVariant},
    text_field::{
        EmailField, InputAffix, PasswordField, PhoneField, SearchField, TextField, TextFieldEvent,
        TextFieldProps, TextFieldVariant, UrlField,
    },
    themes::Themes,
    time_picker::{TimePicker, TimePickerEvent, TimePickerProps},
    timeline::{Timeline, TimelineEntry, TimelineProps, TimelineVariant},
    timezone_picker::{TimezonePicker, TimezonePickerEvent, TimezonePickerProps},
    toast::{Snackbar, Toast, ToastEvent, ToastProps, ToastVariant},
    toggle_button::{ToggleButton, ToggleButtonEvent, ToggleButtonProps, ToggleButtonVariant},
    tooltip::{Tooltip, TooltipProps},
    tour::{Tour, TourEvent, TourProps, TourStep},
    transfer_list::{TransferList, TransferListEvent, TransferListProps, TransferListVariant},
    tree::{Tree, TreeEvent, TreeProps, TreeVariant},
    tree_select::{TreeSelect, TreeSelectEvent, TreeSelectProps, TreeSelectVariant},
    tree_table::{TreeTable, TreeTableEvent, TreeTableNode, TreeTableProps, TreeTableVariant},
    treemap::{Treemap, TreemapEvent, TreemapProps},
    validation_summary::{ValidationSummary, ValidationSummaryEvent, ValidationSummaryProps},
    video_frame::{VideoFrame, VideoFrameEvent, VideoFrameProps},
    week_view::{DayView, WeekView, WeekViewEvent, WeekViewProps, WeekViewVariant},
};

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(registry: &mut Registry) {
    registry
        .assets(assets!())
        .setup(style::themes::setup)
        .module::<Themes>()
        .register::<Button>()
        .register::<IconButton>()
        .register::<ToggleButton>()
        .register::<ButtonGroup>()
        .register::<SplitButton>()
        .register::<LinkButton>()
        .register::<FloatingActionButton>()
        .register::<CopyButton>()
        .register::<HoldButton>()
        .register::<LoadingButton>()
        .register::<KeyCap>()
        .register::<CloseButton>()
        .register::<TextField>()
        .register::<PasswordField>()
        .register::<SearchField>()
        .register::<EmailField>()
        .register::<PhoneField>()
        .register::<UrlField>()
        .register::<InputAffix>()
        .register::<TextArea>()
        .register::<AutoGrowInput>()
        .register::<LineChart>()
        .register::<AreaChart>()
        .register::<BarChart>()
        .register::<StackedBarChart>()
        .register::<PieChart>()
        .register::<DonutChart>()
        .register::<ScatterChart>()
        .register::<BubbleChart>()
        .register::<Heatmap>()
        .register::<RadarChart>()
        .register::<BoxPlot>()
        .register::<CandlestickChart>()
        .register::<Histogram>()
        .register::<Sparkline>()
        .register::<Treemap>()
        .register::<SankeyChart>()
        .register::<GaugeChart>()
        .register::<FunnelChart>()
        .register::<ChartLegend>()
        .register::<ChartTooltip>()
        .register::<Calendar>()
        .register::<Countdown>()
        .register::<TimezonePicker>()
        .register::<AgendaView>()
        .register::<WeekView>()
        .register::<DayView>()
        .register::<MonthPicker>()
        .register::<YearPicker>()
        .register::<DatePicker>()
        .register::<DateRangePicker>()
        .register::<DateTimePicker>()
        .register::<TimePicker>()
        .register::<OtpInput>()
        .register::<PinInput>()
        .register::<MaskedInput>()
        .register::<InlineEdit>()
        .register::<TagInput>()
        .register::<Select>()
        .register::<NativeSelect>()
        .register::<Combobox>()
        .register::<MultiSelect>()
        .register::<RadioGroup>()
        .register::<RadioCard>()
        .register::<SegmentedControl>()
        .register::<ChipSelect>()
        .register::<ListBox>()
        .register::<TreeSelect>()
        .register::<Cascader>()
        .register::<TransferList>()
        .register::<ColorSwatchPicker>()
        .register::<IconPicker>()
        .register::<Checkbox>()
        .register::<ToggleChip>()
        .register::<CheckboxGroup>()
        .register::<CheckCard>()
        .register::<TriStateCheckbox>()
        .register::<Switch>()
        .register::<RockerSwitch>()
        .register::<PowerToggle>()
        .register::<NumberField>()
        .register::<Stepper>()
        .register::<CurrencyInput>()
        .register::<PercentInput>()
        .register::<UnitInput>()
        .register::<Slider>()
        .register::<RangeSlider>()
        .register::<VerticalSlider>()
        .register::<Rating>()
        .register::<ScrubbableNumber>()
        .register::<Text>()
        .register::<Heading>()
        .register::<Label>()
        .register::<Caption>()
        .register::<Truncate>()
        .register::<Blockquote>()
        .register::<Code>()
        .register::<Kbd>()
        .register::<CodeBlock>()
        .register::<Highlight>()
        .register::<NumberDisplay>()
        .register::<MonoReadout>()
        .register::<RelativeTime>()
        .register::<StatusDot>()
        .register::<LedIndicator>()
        .register::<Spinner>()
        .register::<ProgressBar>()
        .register::<ProgressRing>()
        .register::<Badge>()
        .register::<Tag>()
        .register::<Counter>()
        .register::<Indicator>()
        .register::<Skeleton>()
        .register::<Tooltip>()
        .register::<Alert>()
        .register::<Toast>()
        .register::<EmptyState>()
        .register::<Barcode>()
        .register::<QrCode>()
        .register::<Image>()
        .register::<Thumbnail>()
        .register::<AspectRatio>()
        .register::<Avatar>()
        .register::<AvatarGroup>()
        .register::<Icon>()
        .register::<Logo>()
        .register::<VideoFrame>()
        .register::<Box>()
        .register::<Stack>()
        .register::<HStack>()
        .register::<VStack>()
        .register::<Grid>()
        .register::<Spacer>()
        .register::<Divider>()
        .register::<Container>()
        .register::<Center>()
        .register::<ScrollArea>()
        .register::<SafeArea>()
        .register::<Panel>()
        .register::<Card>()
        .register::<Frame>()
        .register::<Link>()
        .register::<Anchor>()
        .register::<SkipLink>()
        .register::<BackButton>()
        .register::<Breadcrumb>()
        .register::<Pagination>()
        .register::<Tab>()
        .register::<NavItem>()
        .register::<MenuItem>()
        .register::<StepIndicator>()
        .register::<PageDots>()
        .register::<Form>()
        .register::<AddressForm>()
        .register::<LoginForm>()
        .register::<SignupForm>()
        .register::<PaymentCardForm>()
        .register::<FormField>()
        .register::<FieldSet>()
        .register::<FormSection>()
        .register::<FormWizard>()
        .register::<ValidationSummary>()
        .register::<SearchBar>()
        .register::<FilterBar>()
        .register::<SortMenu>()
        .register::<FilterPanel>()
        .register::<DynamicFieldList>()
        .register::<KeyValueEditor>()
        .register::<QueryBuilder>()
        .register::<SurveyQuestion>()
        .register::<ConsentForm>()
        .register::<SignaturePad>()
        .register::<VirtualTable>()
        .register::<EditableTable>()
        .register::<VirtualList>()
        .register::<List>()
        .register::<DescriptionList>()
        .register::<PivotTable>()
        .register::<TreeTable>()
        .register::<PropertyGrid>()
        .register::<Tree>()
        .register::<Timeline>()
        .register::<Feed>()
        .register::<Kanban>()
        .register::<CardGrid>()
        .register::<Masonry>()
        .register::<StatCard>()
        .register::<KpiStrip>()
        .register::<Comparison>()
        .register::<DiffViewer>()
        .register::<JsonViewer>()
        .register::<LogViewer>()
        .register::<GanttChart>()
        .register::<Menu>()
        .register::<DropdownMenu>()
        .register::<ContextMenu>()
        .register::<HamburgerMenu>()
        .register::<CommandPalette>()
        .register::<Spotlight>()
        .register::<Tabs>()
        .register::<SegmentedNav>()
        .register::<SideBar>()
        .register::<NavigationRail>()
        .register::<TabBar>()
        .register::<Toolbar>()
        .register::<NavBar>()
        .register::<MenuBar>()
        .register::<MegaMenu>()
        .register::<StepsNav>()
        .register::<TableOfContents>()
        .register::<AppSwitcher>()
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>()
        .register::<Dialog>()
        .register::<AlertDialog>()
        .register::<FullscreenModal>()
        .register::<Drawer>()
        .register::<Sheet>()
        .register::<Overlay>()
        .register::<Popover>()
        .register::<HoverCard>()
        .register::<Callout>()
        .register::<Coachmark>()
        .register::<Tour>()
        .register::<Banner>()
        .register::<Notification>()
        .register::<Snackbar>()
        .register::<ActionSheet>()
        .register::<InlineConfirm>()
        .register::<Lightbox>()
        .register::<NotificationCenter>()
        .register::<DataTable>();
}
