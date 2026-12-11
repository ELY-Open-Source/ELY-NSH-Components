import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2411 LngTerminal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2411" } });
  await measure(app, "2411 LngTerminal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2411 LNGTERMINAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
