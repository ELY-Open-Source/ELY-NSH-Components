import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1535 WidgetComplication: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1535" } });
  await measure(app, "1535 WidgetComplication mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1535 WIDGETCOMPLICATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
