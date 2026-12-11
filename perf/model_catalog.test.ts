import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2584 ModelCatalog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2584" } });
  await measure(app, "2584 ModelCatalog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2584 MODELCATALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
