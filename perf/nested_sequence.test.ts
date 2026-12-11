import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1405 NestedSequence: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1405" } });
  await measure(app, "1405 NestedSequence mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1405 NESTEDSEQUENCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
