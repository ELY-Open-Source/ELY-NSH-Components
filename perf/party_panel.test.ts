import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2129 PartyPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2129" } });
  await measure(app, "2129 PartyPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2129 PARTYPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
