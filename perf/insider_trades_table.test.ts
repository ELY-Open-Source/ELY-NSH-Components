import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0428 InsiderTradesTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0428" } });
  await measure(app, "0428 InsiderTradesTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0428 INSIDERTRADESTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
