import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1077 ReportBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1077" } });
  await measure(app, "1077 ReportBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1077 REPORTBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
