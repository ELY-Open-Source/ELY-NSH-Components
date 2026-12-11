import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2439 GridManagerList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2439" } });
  await measure(app, "2439 GridManagerList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2439 GRIDMANAGERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
