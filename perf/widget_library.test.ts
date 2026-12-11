import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1075 WidgetLibrary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1075" } });
  await measure(app, "1075 WidgetLibrary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1075 WIDGETLIBRARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
