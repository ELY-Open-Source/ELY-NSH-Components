import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1227 ErDiagram: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1227" } });
  await measure(app, "1227 ErDiagram theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
