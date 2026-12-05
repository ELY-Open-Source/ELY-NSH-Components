import { colorScheme, computed, effect, type JSX, List, mount, platform, Scroll, setColorScheme, signal, Storage, Text, token, View, windowSize } from "nsh";
import { Themes } from "ely-nsh";
import { createNavStack, NavPage, NavStack } from "nsh/base";
import { isAvailable as hasWindow, Window } from "nsh/desktop";
import { catalog, type Entry } from "./catalog";
import { copy, domains, themeNames } from "./copy";

type Scheme = "system" | "light" | "dark";
type Row = { header: string } | { entry: Entry };
type Route = { name: "index" } | { name: "demo"; entry: Entry };

const SCHEMES: Scheme[] = ["system", "light", "dark"];

const rows: Row[] = catalog.flatMap((entry, i) =>
  i === 0 || catalog[i - 1].domain !== entry.domain ? [{ header: entry.domain }, { entry }] : [{ entry }],
);
const headers = rows.flatMap((row, i) => ("header" in row ? [i] : []));
// NSH's touch idioms (phone, pad; on the web a coarse pointer) get 44 pt targets whatever the layout (A40).
const touch = !platform.desktop;
const desktop = computed(() => windowSize().width >= (platform.desktop ? 700 : 900));
const selected = signal<Entry | null>(catalog[0] ?? null);
const scheme = signal<Scheme>("system");
const themeIds = Themes.ids();
const theme = signal<string | null>(null);
const accents = signal<string[]>([]);
const nav = createNavStack<Route>([{ name: "index" }]);

// Omarchy's theme brings its own light or dark, so the appearance choice waits while it is the theme.
const omarchy = () => theme() === "omarchy";
// The saved choice, else the first theme: Omarchy's in its session. Choosing a built-in theme turns following off.
Storage.getItem("theme").then((saved) => {
  if (saved && !themeIds.includes(saved)) console.error(`gallery: saved theme ${saved} is gone; using ${themeIds[0]}`);
  theme.set(saved && themeIds.includes(saved) ? saved : themeIds[0]);
});
// The appearance applies once the theme has landed: leaving Omarchy hands light and dark back to the system first.
effect(() => {
  const id = theme();
  const chosen = scheme();
  if (id === null) return;
  Themes.set(id)
    .then(() => {
      if (theme() === id && id !== "omarchy") setColorScheme(chosen);
    })
    .catch((error) => console.error(`gallery: theme ${id} failed`, error));
});
effect(() => {
  const dark = colorScheme() === "dark";
  Themes.accents(dark)
    .then((list) => accents.set(list))
    .catch((error) => console.error("gallery: theme accents failed", error));
});

function chooseTheme(id: string) {
  theme.set(id);
  Storage.setItem("theme", id).catch((error) => console.error(`gallery: saving theme ${id} failed`, error));
}

function themeName(id: string) {
  const name = themeNames[id];
  if (!name) throw new Error(`gallery: no name for theme ${id}`);
  return name;
}

function domainLabel(domain: string) {
  const label = domains[domain];
  if (!label) throw new Error(`gallery: no label for domain ${domain}`);
  return label;
}

/** A recycled cell: everything reads the row accessor where it is used, so the cell follows its current row. */
function IndexRow(props: { row: () => Row; onOpen: (entry: Entry) => void }) {
  const header = () => {
    const row = props.row();
    return "header" in row ? row.header : null;
  };
  const entry = () => {
    const row = props.row();
    return "entry" in row ? row.entry : null;
  };
  return (
    <>
      <If when={header()}>
        {(domain) => (
          <View class="h-12 justify-end px-6 pb-2 bg-background">
            <Text class="text-[10px] uppercase tracking-widest font-medium text-muted-foreground">{domainLabel(domain())}</Text>
          </View>
        )}
      </If>
      <If when={entry()}>{(current) => <EntryRow entry={current} onOpen={props.onOpen} />}</If>
    </>
  );
}

function EntryRow(props: { entry: () => Entry; onOpen: (entry: Entry) => void }) {
  const current = () => selected()?.name === props.entry().name && desktop();
  return (
    <View
      role="button"
      accessibilityLabel={props.entry().name}
      class={touch ? "h-11 flex-row items-center gap-4 px-6 active:bg-muted" : "h-9 flex-row items-center gap-4 px-6 hover:bg-muted active:bg-muted"}
      onPress={() => props.onOpen(props.entry())}
    >
      <Text class="w-10 font-mono text-[11px] text-muted-foreground tabular-nums">{props.entry().id}</Text>
      <Text class={current() ? "flex-1 text-[13px] font-medium text-foreground" : "flex-1 text-[13px] font-light text-muted-foreground"}>
        {props.entry().name}
      </Text>
      <View class={current() ? "size-1.5 rounded-full bg-primary" : "size-1.5"} />
    </View>
  );
}

function Index(props: { onOpen: (entry: Entry) => void }) {
  return (
    <List
      testID="index"
      accessibilityLabel={copy.index}
      each={rows}
      estimatedItemSize={touch ? 44 : 36}
      stickyHeaderIndices={headers}
      class="flex-1"
      contentClass="pb-9"
    >
      {(row) => <IndexRow row={row} onOpen={props.onOpen} />}
    </List>
  );
}

function Appearance() {
  return (
    <View role="radiogroup" accessibilityLabel={copy.appearance} class="flex-row items-center gap-4">
      <If when={desktop()}>
        <Text class="text-[10px] uppercase tracking-widest font-medium text-muted-foreground">{copy.appearance}</Text>
      </If>
      <View class="flex-row border border-border rounded-sm">
        {SCHEMES.map((option) => (
          <View
            role="radio"
            accessibilityState={{ checked: scheme() === option && !omarchy(), disabled: omarchy() }}
            class={`${touch ? "h-11 min-w-11 px-3" : "h-8 px-3"} items-center justify-center ${omarchy() ? "opacity-40" : scheme() === option ? "bg-foreground" : "hover:bg-muted"}`}
            onPress={() => {
              if (!omarchy()) scheme.set(option);
            }}
          >
            <Text class={scheme() === option && !omarchy() ? "text-[10px] uppercase tracking-widest font-medium text-background" : "text-[10px] uppercase tracking-widest font-medium text-muted-foreground"}>
              {copy.schemes[option]}
            </Text>
          </View>
        ))}
      </View>
    </View>
  );
}

/** The themes as rows of five pads in their accents, Omarchy's first in its session; switching keeps every component's state. */
function ThemePads() {
  const pad = touch ? "size-11" : "size-6";
  return (
    <View role="radiogroup" accessibilityLabel={copy.theme} class="gap-4">
      <Text class="text-[10px] uppercase tracking-widest font-medium text-muted-foreground">{copy.theme}</Text>
      <View class="flex-row flex-wrap gap-1 w-fit" style={{ maxWidth: touch ? 236 : 136 }}>
        {themeIds.map((id, i) => (
          <View
            role="radio"
            accessibilityLabel={themeName(id)}
            accessibilityState={{ checked: theme() === id }}
            class={`${pad} rounded-sm p-0.5 border ${theme() === id ? "border-foreground" : "border-transparent hover:border-border"}`}
            onPress={() => chooseTheme(id)}
          >
            <View class="flex-1 rounded-[2px]" style={{ backgroundColor: theme() === id ? token("primary") : accents()[i] }} />
          </View>
        ))}
      </View>
    </View>
  );
}

/** Loads an entry's demo module when first shown; only the latest selection's load lands. */
function Demo(props: { entry: Entry }) {
  const shown = signal<(() => JSX.Element) | null>(null);
  const failed = signal(false);
  let latest = 0;
  effect(() => {
    const entry = props.entry;
    const load = ++latest;
    shown.set(null);
    failed.set(false);
    if (!entry.demo) {
      console.error(`gallery: ${entry.name} has no demo`);
      failed.set(true);
      return;
    }
    entry.demo().then(
      (module) => load === latest && shown.set(() => module.default),
      (error) => {
        console.error(`gallery: demo ${entry.name} failed to load`, error);
        if (load === latest) failed.set(true);
      },
    );
  });
  return (
    <Scroll testID="stage" class="flex-1" contentClass="min-h-full items-center justify-center p-9">
      <If when={shown()}>{(Shown) => Shown()()}</If>
      <If when={failed()}>
        <Text class="text-[10px] uppercase tracking-widest font-medium text-destructive">{copy.demoError}</Text>
      </If>
    </Scroll>
  );
}

function Heading(props: { entry: Entry }) {
  return (
    <View class="flex-row items-baseline gap-4">
      <Text class="text-2xl font-bold text-foreground">{props.entry.name}</Text>
      <Text class="font-mono text-[12px] text-muted-foreground tabular-nums">{props.entry.id}</Text>
    </View>
  );
}

function Desktop() {
  return (
    <View class="flex-1 flex-row">
      <View class="w-72 border-r border-border">
        <View class="h-24 justify-end px-6 pb-6">
          <Text class="text-[13px] font-bold uppercase tracking-widest text-foreground">{copy.windowTitle}</Text>
        </View>
        <View class="px-6 pb-9">
          <ThemePads />
        </View>
        <Index onOpen={(entry) => selected.set(entry)} />
      </View>
      <View class="flex-1">
        <View class="h-24 flex-row items-end justify-between px-9 pb-6">
          <If when={selected()}>{(entry) => <Heading entry={entry()} />}</If>
          <Appearance />
        </View>
        <If when={selected()}>{(entry) => <Demo entry={entry()} />}</If>
      </View>
    </View>
  );
}

function Phone() {
  return (
    <NavStack state={nav} class="flex-1">
      {(route): JSX.Element =>
        route.name === "index" ? (
          <NavPage
            title={copy.windowTitle}
            header={
              <View class="h-14 justify-center px-6 border-b border-border">
                <Text class="text-[13px] font-bold uppercase tracking-widest text-foreground">{copy.windowTitle}</Text>
              </View>
            }
          >
            <View class="flex-1">
              <View class="gap-6 px-6 py-6">
                <ThemePads />
                <Appearance />
              </View>
              <Index onOpen={(entry) => nav.push({ name: "demo", entry })} />
            </View>
          </NavPage>
        ) : (
          <NavPage
            title={route.entry.name}
            header={
              <View class="h-14 flex-row items-center gap-4 px-6 border-b border-border">
                <View role="button" accessibilityLabel={copy.back} class="size-11 -ml-3 items-center justify-center" onPress={() => nav.pop()}>
                  <Text class="text-lg text-foreground">←</Text>
                </View>
                <Heading entry={route.entry} />
              </View>
            }
          >
            <Demo entry={route.entry} />
            <View class="gap-6 px-6 py-6">
              <ThemePads />
              <Appearance />
            </View>
          </NavPage>
        )
      }
    </NavStack>
  );
}

function App() {
  if (hasWindow) Window.setTitle(copy.windowTitle);
  return (
    <View testID="gallery" class="flex-1 bg-background">
      <If when={desktop()} else={<Phone />}>
        <Desktop />
      </If>
    </View>
  );
}

mount(App);
