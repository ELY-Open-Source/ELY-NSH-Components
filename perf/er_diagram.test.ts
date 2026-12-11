import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1227 ErDiagram: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1227" } });
  await measure(app, "1227 ErDiagram mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1227 ERDIAGRAM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
