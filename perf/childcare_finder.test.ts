import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2517 ChildcareFinder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2517" } });
  await measure(app, "2517 ChildcareFinder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2517 CHILDCAREFINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
