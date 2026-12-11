import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2449 ConstructionSites: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2449" } });
  await measure(app, "2449 ConstructionSites mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2449 CONSTRUCTIONSITES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
