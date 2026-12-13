import { colorScheme, computed, effect, List, mount, Scroll, setColorScheme, signal, Storage, Text, untracked, UrlScheme, View, windowSize, type JSX, type ListRef } from "nsh";
import { Button, Icon, Themes } from "ely/ui";
import { copy, fill } from "./gallery/copy";
import { pages, type Page } from "./gallery/pages";

const themes = Themes.list();
// Below this width the component list sits above the page; from it the tree of domains sits beside it.
const WIDE = 768;
// Storage keys of the page, the theme, the Omarchy hook setting and the light or dark choice, restored at launch.
const PAGE = "page";
const THEME = "theme";
const HOOK = "hook";
const SCHEME = "scheme";
// Theme 11: follows the Omarchy theme, offered only on Omarchy.
const OMARCHY = "omarchy";
const SCHEMES = ["light", "dark"] as const;
type Scheme = (typeof SCHEMES)[number];
// A page in the address: `#0301`.
const LINK = /#(\d{4})$/;

/** A row of the wide sidebar's tree: a domain, a subcategory of it or a page; `page` is the index of the page or the branch's first. */
type Row = { kind: "domain" | "group" | "page"; key: string; page: number };

const branch = (page: Page) => `${page.domain}/${page.group}`;
const domainName = (page: Page) => copy.domains[page.domain as keyof typeof copy.domains];
const groupName = (page: Page) => copy.groups[page.domain as keyof typeof copy.groups][page.group - 1];
// The tree opens with the page's highest branch in view when the page is at most this many rows below it.
const CONTEXT = 16;
// The pages under each domain and subcategory key.
const counts = new Map<string, number>();
for (const page of pages) for (const key of [page.domain, branch(page)]) counts.set(key, (counts.get(key) ?? 0) + 1);

/** The tree's rows with the domains and subcategories in `expanded` open. */
function rows(expanded: ReadonlySet<string>): Row[] {
  const out: Row[] = [];
  pages.forEach((page, i) => {
    const previous = pages[i - 1];
    if (previous?.domain !== page.domain) out.push({ kind: "domain", key: page.domain, page: i });
    if (!expanded.has(page.domain)) return;
    if (previous?.domain !== page.domain || previous.group !== page.group) out.push({ kind: "group", key: branch(page), page: i });
    if (expanded.has(branch(page))) out.push({ kind: "page", key: page.number, page: i });
  });
  return out;
}

/** The page the address names, or -1. */
function linked(): number {
  const number = UrlScheme.url()?.match(LINK)?.[1];
  return number === undefined ? -1 : pages.findIndex((page) => page.number === number);
}

/** One button per theme, the current one filled; on Omarchy also theme 11 and the hook toggle; leaving 11 gives light/dark back to the system, so `onTheme` puts back the one chosen. */
function ThemeSwitcher(props: { wide: boolean; onTheme: () => void }) {
  const current = signal(themes[0].id);
  const omarchy = signal(Themes.follow(false));
  const hooked = signal(false);
  const choose = async (id: string) => {
    if (id === OMARCHY) Themes.follow(true);
    else {
      Themes.follow(false);
      await Themes.set(id);
      props.onTheme();
    }
    current.set(id);
    await Storage.setItem(THEME, id);
  };
  const hook = async (on: boolean) => {
    Themes.hook(on);
    hooked.set(on);
    await Storage.setItem(HOOK, on ? "on" : "off");
  };
  Storage.getItem(HOOK).then((on) => hooked.set(on === "on"));
  Storage.getItem(THEME).then((id) => {
    if (id !== null && (themes.some((theme) => theme.id === id) || (omarchy() && id === OMARCHY))) return choose(id);
    if (omarchy()) return choose(OMARCHY);
  });
  const ids = computed(() => [...themes.map((theme) => ({ id: theme.id, name: theme.name })), ...(omarchy() ? [{ id: OMARCHY, name: copy.omarchy.theme }] : [])]);
  return (
    <View class={props.wide ? "flex-1 gap-2" : "gap-2"}>
      <View class="flex-row items-center gap-2">
        <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{copy.theme}</Text>
        <Scroll horizontal class="flex-1">
          <View testID="themes" class="flex-row gap-2">
            {ids().map((theme) => (
              <Button
                label={theme.name}
                size="small"
                variant={current() === theme.id ? "primary" : "outline"}
                onPress={() => choose(theme.id)}
              />
            ))}
          </View>
        </Scroll>
      </View>
      {omarchy() ? (
        <View class="flex-row">
          <Button label={hooked() ? copy.omarchy.hookOn : copy.omarchy.hookOff} size="small" variant="outline" onPress={() => hook(!hooked())} />
        </View>
      ) : null}
    </View>
  );
}

/** Light and dark: the one shown filled. */
function SchemeSwitcher(props: { onChoose: (scheme: Scheme) => void }) {
  return (
    <View class="flex-row gap-2">
      {SCHEMES.map((scheme) => (
        <Button label={copy.scheme[scheme]} size="small" variant={colorScheme() === scheme ? "primary" : "outline"} onPress={() => props.onChoose(scheme)} />
      ))}
    </View>
  );
}

/** A domain or subcategory row: its sign, name and count; a press opens or closes it. */
function Branch(props: { row: Row; open: boolean; onPress: () => void }) {
  const domain = () => props.row.kind === "domain";
  return (
    <View testID={props.row.key} role="button" class={`flex-row items-center gap-2 pr-2 hover:bg-muted ${domain() ? "h-8 pl-2" : "h-7 pl-6"}`} onPress={props.onPress}>
      <Icon glyph={props.open ? "minus" : "plus"} size="small" variant="muted" />
      <Text class={`flex-1 truncate font-mono text-xs font-medium uppercase ${domain() ? "text-foreground" : "text-muted-foreground"}`}>
        {domain() ? domainName(pages[props.row.page]) : groupName(pages[props.row.page])}
      </Text>
      <Text class="font-mono text-xs text-muted-foreground">{counts.get(props.row.key)}</Text>
    </View>
  );
}

function App() {
  const selected = signal(0);
  const demo = signal<{ Demo: () => JSX.Element } | null>(null);
  const expanded = signal<ReadonlySet<string>>(new Set());
  const tree = computed(() => rows(expanded()));
  const wide = computed(() => windowSize().width >= WIDE);
  const restored = signal(false);
  let strip: ListRef | undefined;
  let branches: ListRef | undefined;
  const open = (i: number) => {
    selected.set(i);
    demo.set(null);
    pages[i].load().then((loaded) => {
      if (selected() === i) demo.set(loaded);
    });
    const url = UrlScheme.url();
    if (url !== null) UrlScheme.setUrl(`${url.replace(/#.*$/, "")}#${pages[i].number}`);
  };
  const show = (i: number) => {
    open(i);
    return Storage.setItem(PAGE, pages[i].number);
  };
  const toggle = (key: string) => {
    const next = new Set(expanded());
    if (!next.delete(key)) next.add(key);
    expanded.set(next);
  };
  const reveal = (i: number) => expanded.set(new Set([...untracked(expanded), pages[i].domain, branch(pages[i])]));
  const row = (i: number) => untracked(tree).findIndex((entry) => entry.key === pages[i].number);
  // The page's domain row, else its subcategory's, when near enough above it to show both; else the page a few rows down.
  const top = (i: number) => {
    const at = row(i);
    const near = [pages[i].domain, branch(pages[i])].map((key) => untracked(tree).findIndex((entry) => entry.key === key)).find((r) => at - r <= CONTEXT);
    return Math.max(0, near ?? at - CONTEXT / 2);
  };
  const start = (i: number) => {
    reveal(i);
    open(i);
    restored.set(true);
  };
  const first = linked();
  if (first >= 0) start(first);
  else Storage.getItem(PAGE).then((number) => start(Math.max(0, pages.findIndex((page) => page.number === number))));
  // The light or dark chosen, kept; until there is one the app follows the system.
  let scheme: Scheme | null = null;
  const pick = (chosen: Scheme) => {
    scheme = chosen;
    setColorScheme(chosen);
  };
  const choose = (chosen: Scheme) => {
    pick(chosen);
    return Storage.setItem(SCHEME, chosen);
  };
  Storage.getItem(SCHEME).then((stored) => {
    if (stored === "light" || stored === "dark") pick(stored);
  });
  UrlScheme.on("change", () => {
    const i = linked();
    if (i < 0 || i === selected()) return;
    reveal(i);
    show(i);
    if (wide()) branches?.scrollToIndex({ index: row(i), animated: false, viewPosition: 0.5 });
    else strip?.scrollToIndex({ index: i, animated: false });
  });
  effect(() => console.log(`appearance ${colorScheme()} at ${Date.now()}`));
  // Each list is built once the page is known, so it opens at the page's row before its first frame.
  const narrow = () => (
    <View class="gap-2 border-b-2 border-border p-4">
      <View class="flex-row justify-between">
        <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{copy.components}</Text>
        <Text class="font-mono text-xs text-muted-foreground">{fill(copy.count, { n: pages.length })}</Text>
      </View>
      {restored() ? (
        <List
          ref={(node) => (strip = node)}
          each={pages}
          keyExtractor={(page) => page.number}
          initialScrollIndex={untracked(selected)}
          horizontal
          class="h-8"
          contentClass="gap-2"
        >
          {(page, i) => (
            <Button
              label={`${page().number} ${page().name}`}
              size="small"
              variant={selected() === i() ? "primary" : "outline"}
              onPress={() => show(i())}
            />
          )}
        </List>
      ) : null}
    </View>
  );
  // A recycled cell shows whichever row it holds now.
  const cell = (item: Row) => {
    if (item.kind === "page") {
      const page = pages[item.page];
      return (
        <View role="button" class={`h-7 justify-center pl-12 pr-2 ${selected() === item.page ? "bg-accent" : "hover:bg-muted"}`} onPress={() => show(item.page)}>
          <Text class={`truncate font-mono text-xs uppercase ${selected() === item.page ? "font-medium text-accent-foreground" : "text-foreground"}`}>
            {`${page.number} ${page.name}`}
          </Text>
        </View>
      );
    }
    return <Branch row={item} open={expanded().has(item.key)} onPress={() => toggle(item.key)} />;
  };
  const sidebar = () => (
    <View class="w-72 border-r-2 border-border">
      <View class="flex-row justify-between px-4 pb-2 pt-4">
        <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{copy.components}</Text>
        <Text class="font-mono text-xs text-muted-foreground">{fill(copy.count, { n: pages.length })}</Text>
      </View>
      {restored() ? (
        <List
          testID="tree"
          ref={(node) => (branches = node)}
          each={tree()}
          keyExtractor={(entry) => entry.key}
          initialScrollIndex={top(untracked(selected))}
          class="flex-1"
          contentClass="px-2 pb-4"
        >
          {(entry) => <View>{cell(entry())}</View>}
        </List>
      ) : null}
    </View>
  );
  return (
    <View testID="gallery" class="flex-1 bg-background pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]">
      <View class={wide() ? "flex-row items-center gap-6 border-b-2 border-border px-6 py-3" : "gap-3 border-b-2 border-border p-4"}>
        <Text class="font-mono text-lg font-medium uppercase text-foreground">{copy.title}</Text>
        <ThemeSwitcher wide={wide()} onTheme={() => { if (scheme) setColorScheme(scheme); }} />
        {wide() ? <SchemeSwitcher onChoose={choose} /> : null}
      </View>
      <View class={wide() ? "flex-1 flex-row" : "flex-1"}>
        {wide() ? sidebar() : narrow()}
        <Scroll class="flex-1">
          <View class={wide() ? "gap-6 px-8 py-6" : "gap-4 p-6"}>
            {wide() ? (
              <View class="gap-2">
                <Text class="font-mono text-xs uppercase text-muted-foreground">{domainName(pages[selected()])} / {groupName(pages[selected()])}</Text>
                <Text class="font-mono text-2xl font-medium uppercase text-foreground">
                  {pages[selected()].number} {pages[selected()].name}
                </Text>
              </View>
            ) : (
              <Text class="font-mono text-lg font-medium uppercase text-foreground">
                {pages[selected()].number} {pages[selected()].name}
              </Text>
            )}
            {(() => {
              const loaded = demo();
              return loaded ? <loaded.Demo /> : null;
            })()}
          </View>
        </Scroll>
      </View>
    </View>
  );
}

mount(App);
