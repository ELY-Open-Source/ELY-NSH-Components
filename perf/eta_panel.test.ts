import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1642 EtaPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1642" } });
  await measure(app, "1642 EtaPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1642 ETAPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
