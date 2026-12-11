import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2154 GachaResults: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2154" } });
  await measure(app, "2154 GachaResults mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2154 GACHARESULTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
