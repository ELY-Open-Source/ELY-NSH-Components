import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0144 TreeTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0144" } });
  await measure(app, "0144 TreeTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0144 TREETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
