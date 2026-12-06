import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  Alert, Badge, Button, Counter, EmptyState, Indicator, LedIndicator, ProgressBar, ProgressRing, Skeleton, Spinner, StatusDot,
  Tag, Toast, Tooltip,
} from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const removed = signal(0), pressed = signal(0), dismissed = signal(0), action = signal(0), toast = signal(false), closed = signal(0);
  const count = signal(3), note = signal("First message");
  const probes: [string, () => JSX.Element][] = [
    ["Badge", () => <Badge text="Probe" />],
    ["Tag", () => <Tag text="Probe" variant="removable" onRemove={() => removed.set(removed() + 1)} />],
    ["StatusDot", () => <StatusDot label="Probe link" status="active" />],
    ["LedIndicator", () => <LedIndicator label="Probe clip" status="error" />],
    ["Spinner", () => <Spinner label="Probe spin" />],
    ["ProgressBar", () => <ProgressBar label="Probe bar" value={40} />],
    ["ProgressNaN", () => <ProgressBar label="Probe nan" value={NaN} />],
    ["ProgressRing", () => <ProgressRing label="Probe ring" value={40} />],
    ["Skeleton", () => <Skeleton />],
    ["Counter", () => <Counter label="Probe count" value={count()} />],
    ["Indicator", () => <Indicator glyph="record" label="Probe inbox" count={count()} onPress={() => pressed.set(pressed() + 1)} />],
    ["IndicatorBare", () => <Indicator glyph="record" count={3} />],
    ["Tooltip", () => <Tooltip text="Probe tip"><Button label="Probe trigger" onPress={() => pressed.set(pressed() + 1)} /></Tooltip>],
    ["TooltipPair", () => (
      <View>
        <Tooltip text="Probe tip"><Button label="Probe trigger" onPress={() => pressed.set(pressed() + 1)} /></Tooltip>
        <Button label="Probe next" />
      </View>
    )],
    ["Alert", () => <Alert title="Probe alert" message="Probe detail" onDismiss={() => dismissed.set(dismissed() + 1)} />],
    ["Toast", () => (
      <View>
        <Button label="Probe show" onPress={() => toast.set(true)} />
        <Toast message="Probe toast" open={toast()} duration={1000} onClose={() => { toast.set(false); closed.set(closed() + 1); }} />
      </View>
    )],
    ["ToastUpdate", () => (
      <View>
        <Button label="Probe update" onPress={() => note.set("Updated message")} />
        <Toast message={note()} open={true} duration={60000} onClose={() => closed.set(closed() + 1)} />
      </View>
    )],
    ["EmptyState", () => <EmptyState title="Probe empty" action="Probe act" onAction={() => action.set(action() + 1)} />],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`removed=${removed()}`}</Text>
      <Text>{`pressed=${pressed()}`}</Text>
      <Text>{`dismissed=${dismissed()}`}</Text>
      <Text>{`action=${action()}`}</Text>
      <Text>{`closed=${closed()}`}</Text>
    </View>
  );
}

mount(Fixture);
