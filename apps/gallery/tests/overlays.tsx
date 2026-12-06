import { host, type JSX, keymap, mount, signal, Text, View } from "nsh";
import {
  ActionSheet, AlertDialog, Banner, Button, Callout, Coachmark, Dialog, Drawer, FullscreenModal, HoverCard, InlineConfirm,
  Lightbox, Notification, NotificationCenter, Overlay, Popover, Sheet, Snackbar, Tour,
} from "ely-nsh";

// Test-only probes: each control writes what it did as `got=<event>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const got = signal("none");
  const open = signal(false);
  const items = signal([
    { title: "Probe one", body: "Probe body one", time: "2m" },
    { title: "Probe two", body: "Probe body two", time: "1h" },
  ]);
  const opener = <Button label="Probe open" onPress={() => open.set(true)} />;
  const panel = (Panel: (p: any) => JSX.Element) => () => [
    opener,
    <Panel open={open()} title="Probe panel" confirm="Probe yes"
      onClose={() => { got.set("close"); open.set(false); }} onConfirm={() => { got.set("confirm"); open.set(false); }}>
      <Text>Probe content</Text>
    </Panel>,
  ];
  const probes: [string, () => JSX.Element | JSX.Element[]][] = [
    ["Dialog", panel(Dialog)],
    ["AlertDialog", panel(AlertDialog)],
    ["Drawer", panel(Drawer)],
    ["Sheet", panel(Sheet)],
    ["FullscreenModal", panel(FullscreenModal)],
    ["Overlay", panel(Overlay)],
    ["ActionSheet", () => [opener,
      <ActionSheet open={open()} title="Probe take" actions={["Probe play", "Probe rename"]}
        onChoose={({ value }) => { got.set(`choose ${value}`); open.set(false); }} onClose={() => { got.set("close"); open.set(false); }} />]],
    ["ActionSheetLong", () => [opener,
      <ActionSheet open={open()} title="Probe take" actions={Array.from({ length: 14 }, (_, i) => `Probe act ${i}`)}
        onChoose={({ value }) => { got.set(`choose ${value}`); open.set(false); }} onClose={() => open.set(false)} />]],
    ["Popover", () => <Popover trigger="Probe trigger" onOpenChange={({ value }) => got.set(`open ${value}`)}><Text>Probe body</Text></Popover>],
    ["HoverCard", () => [<Button label="Probe away" />, <HoverCard trigger="Probe name" onOpenChange={({ value }) => got.set(`open ${value}`)}><Text>Probe card</Text><Button label="Probe inside" /></HoverCard>]],
    ["Callout", () => <Callout trigger="Probe target"><Text>Probe note</Text></Callout>],
    ["Coachmark", () => [<Button label="Probe away" />, <Coachmark trigger="Probe record" onOpenChange={({ value }) => got.set(`open ${value}`)}><Text>Probe tip</Text></Coachmark>]],
    ["Tour", () => [opener,
      <Tour label="Probe tour" open={open()} onStep={({ value }) => got.set(`step ${value}`)} onClose={() => { got.set("close"); open.set(false); }}
        steps={[{ target: "Probe a", body: "Probe step a" }, { target: "Probe b", body: "Probe step b" }]} />]],
    ["Lightbox", () => {
      const at = signal(0);
      keymap.bind({ right: () => got.set("outside right") });
      return [opener,
        <Lightbox open={open()} index={at()} images={[{ caption: "Probe pic a" }, { caption: "Probe pic b" }]}
          onChange={({ value }) => { got.set(`change ${value}`); at.set(value); }} onClose={() => { got.set("close"); open.set(false); }} />];
    }],
    ["LightboxEmpty", () => <Lightbox open={true} images={[]} onClose={() => got.set("close")} />],
    ["Notification", () => <Notification title="Probe note" message="Probe detail" time="2m" onDismiss={() => got.set("dismiss")} />],
    ["NotificationCenter", () => (
      <NotificationCenter items={items()}
        onDismiss={({ value }) => { got.set(`dismiss ${value}`); items.set(items().filter((_, i) => i !== value)); }}
        onClear={() => { got.set("clear"); items.set([]); }} />
    )],
    ["Banner", () => <Banner title="Probe offline" action="Probe retry" onAction={() => got.set("action")} onDismiss={() => got.set("dismiss")} />],
    ["Snackbar", () => {
      let n = 0;
      return [opener,
        <Snackbar message="Probe deleted" action="Probe undo" open={open()}
          onAction={() => got.set(`action ${++n}`)} onClose={() => open.set(false)} />];
    }],
    ["InlineConfirm", () => <InlineConfirm label="Probe delete" onConfirm={() => got.set("confirm")} />],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`got=${got()}`}</Text>
    </View>
  );
}

mount(Fixture);
