import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  Blockquote, Caption, Code, CodeBlock, Heading, Highlight, Kbd, Label, Link, MonoReadout, NumberDisplay, RelativeTime,
  Text as Body, Truncate,
} from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;
const past = Date.now() - 125 * 1000;

function Fixture() {
  const opened = signal(""), copied = signal(0), linkSize = signal(""), role = signal<"body" | "heading">("body");
  if (only === "TextRole") setTimeout(() => role.set("heading"), 50);
  const probes: [string, () => JSX.Element][] = [
    ["Text", () => <Body text="Probe body" />],
    ["Heading", () => <Heading text="Probe heading" />],
    ["Label", () => <Label text="Probe label" />],
    ["Caption", () => <Caption text="Probe caption" />],
    ["Truncate", () => <Truncate text="Probe truncate" />],
    ["Blockquote", () => <Blockquote text="Probe quote" />],
    ["Code", () => <Code text="probe --code" />],
    ["CodeBlock", () => <CodeBlock code={"a = 1\nb = 2"} onCopy={() => copied.set(copied() + 1)} />],
    ["Kbd", () => <Kbd text="Ctrl + S" />],
    ["Link", () => <Link text="Probe link" href="https://example.com/probe" onOpen={({ href }) => opened.set(href)} />],
    ["Highlight", () => <Highlight text="Mute the kick, then the kick bus" query="KICK" />],
    ["NumberDisplay", () => <NumberDisplay label="Total" unit="smp" value={1234567.5} decimals={1} />],
    ["MonoReadout", () => <MonoReadout label="Tempo" unit="BPM" value={96.5} decimals={1} digits={3} />],
    ["RelativeTime", () => <RelativeTime time={past} />],
    ["TextRole", () => <Body text="Probe role" variant={role()} />],
    ["LinkSize", () => (
      <View style={{ alignSelf: "flex-start" }} onLayout={({ bounds }) => linkSize.set(`${Math.round(bounds.size.width)}x${Math.round(bounds.size.height)}`)}>
        <Link text="Go" href="https://example.com/go" />
      </View>
    )],
    ["RelativeTimeInvalid", () => <RelativeTime time={NaN} />],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`opened=${opened()}`}</Text>
      <Text>{`copied=${copied()}`}</Text>
      <Text>{`link=${linkSize()}`}</Text>
    </View>
  );
}

mount(Fixture);
