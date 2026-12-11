import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2171 EntityInspector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2171" } });
  await measure(app, "2171 EntityInspector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2171 ENTITYINSPECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
