import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0306 Crossfader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0306" } });
  await measure(app, "0306 Crossfader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0306 CROSSFADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
