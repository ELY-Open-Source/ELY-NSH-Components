import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0060 Heading: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0060" } });
  await measure(app, "0060 Heading mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0060 HEADING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
