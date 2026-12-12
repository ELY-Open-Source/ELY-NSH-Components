import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2070 PublishChecklist: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2070" } });
  await measure(app, "2070 PublishChecklist theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
