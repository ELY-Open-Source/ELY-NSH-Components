import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1632 DoorOpenDiagram: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1632" } });
  await measure(app, "1632 DoorOpenDiagram mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1632 DOOROPENDIAGRAM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
