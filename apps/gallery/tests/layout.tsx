import type { JSX } from "nsh";
import { host, mount, signal, Text, View } from "nsh";
import { Box, Button, Card, Center, Container, Divider, Frame, Grid, HStack, Panel, SafeArea, ScrollArea, Spacer, Stack, VStack } from "ely-nsh";

// Test-only probes: each writes a measured size as `<name>=<value>`; the launch parameter `only` mounts one.
const only = host.params.only ?? null;

function Fixture() {
  const before = signal(0), after = signal(0);
  const at = signal("none"), cell = signal("none"), inset = signal("none"), gap = signal("none"), rule = signal("none");
  const size = (set: (v: string) => void) => ({ bounds }: { bounds: { origin: { x: number; y: number }; size: { width: number; height: number } } }) =>
    set(`${Math.round(bounds.origin.x)},${Math.round(bounds.origin.y)},${Math.round(bounds.size.width)}x${Math.round(bounds.size.height)}`);
  const probes: [string, () => JSX.Element][] = [
    ["Box", () => <View style={{ alignSelf: "flex-start" }}><Box><View onLayout={size((v) => at.set(v))}><Text>Boxed</Text></View></Box></View>],
    ["Center", () => <View style={{ height: 300 }}><Center><View onLayout={size((v) => at.set(v))}><Text>Mid</Text></View></Center></View>],
    ["HStack", () => <HStack><Text>One</Text><View onLayout={size((v) => at.set(v))}><Text>Two</Text></View></HStack>],
    ["VStack", () => <VStack><Text>One</Text><View onLayout={size((v) => at.set(v))}><Text>Two</Text></View></VStack>],
    ["Stack", () => <Stack variant="row" size="small"><Text>One</Text><View onLayout={size((v) => at.set(v))}><Text>Two</Text></View></Stack>],
    ["Container", () => <Container size="small"><View onLayout={size((v) => at.set(v))}><Text>Page</Text></View></Container>],
    ["Grid", () => (
      <Grid columns={4}>
        <View onLayout={size((v) => cell.set(v))}><Text>A</Text></View>
        <Text>B</Text><Text>C</Text><Text>D</Text>
      </Grid>
    )],
    ["Spacer", () => (
      <HStack>
        <Text>Left</Text>
        <Spacer />
        <View onLayout={size((v) => gap.set(v))}><Text>Right</Text></View>
      </HStack>
    )],
    ["Divider", () => <View><Divider /><View onLayout={size((v) => rule.set(v))}><Text>Below</Text></View></View>],
    ["SafeArea", () => <SafeArea><View onLayout={size((v) => inset.set(v))}><Text>Inside</Text></View></SafeArea>],
    ["Card", () => <Card label="Probe card"><Text>Card body</Text></Card>],
    ["Panel", () => <Panel label="Probe panel"><Text>Panel body</Text></Panel>],
    ["Frame", () => <Frame label="Probe frame"><Text>Frame body</Text></Frame>],
    ["ContainerRow", () => (
      <View style={{ flexDirection: "row", width: 900 }}>
        <Container size="small"><Text>Page</Text></Container>
        <View style={{ width: 0 }} onLayout={size((v) => cell.set(v))} />
      </View>
    )],
    ["ScrollKeys", () => (
      <View>
        <Button label="Probe before" onPress={() => before.set(before() + 1)} />
        <View style={{ height: 120 }}><ScrollArea label="Probe rows">{Array.from({ length: 40 }, (_, i) => <Text>{`Row ${i}`}</Text>)}</ScrollArea></View>
        <Button label="Probe after" onPress={() => after.set(after() + 1)} />
      </View>
    )],
    ["ScrollFits", () => (
      <View>
        <Button label="Probe before" onPress={() => before.set(before() + 1)} />
        <View style={{ height: 120 }}><ScrollArea label="Probe rows"><Text>Row 0</Text></ScrollArea></View>
        <ScrollArea>{Array.from({ length: 40 }, (_, i) => <Text>{`Row ${i}`}</Text>)}</ScrollArea>
        <Button label="Probe after" onPress={() => after.set(after() + 1)} />
      </View>
    )],
    ["ScrollArea", () => <View style={{ height: 120 }}><ScrollArea label="Probe rows">{Array.from({ length: 40 }, (_, i) => <Text>{`Row ${i}`}</Text>)}</ScrollArea></View>],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`at=${at()}`}</Text>
      <Text>{`cell=${cell()}`}</Text>
      <Text>{`gap=${gap()}`}</Text>
      <Text>{`rule=${rule()}`}</Text>
      <Text>{`inset=${inset()}`}</Text>
      <Text>{`before=${before()}`}</Text>
      <Text>{`after=${after()}`}</Text>
    </View>
  );
}

mount(Fixture);
