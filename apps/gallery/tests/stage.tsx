import { mount, Storage, Text } from "nsh";
import { catalog } from "../catalog";

// Mounts the demo named in storage `demo`, as the gallery's stage does, for that component's test.
const name = await Storage.getItem("demo");
const entry = catalog.find((e) => e.name === name);
if (!entry?.demo) throw new Error(`stage: no demo ${name}`);
const Demo = (await entry.demo()).default;
mount(() => <Demo />);
