import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2336 ScadaSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2336" } });
  await measure(app, "2336 ScadaSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2336 SCADASUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
