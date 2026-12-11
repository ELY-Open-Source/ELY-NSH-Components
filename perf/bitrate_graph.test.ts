import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1484 BitrateGraph: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1484" } });
  await measure(app, "1484 BitrateGraph mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1484 BITRATEGRAPH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
