import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2171 EntityInspector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2171" } });
  await measure(app, "2171 EntityInspector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
