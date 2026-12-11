import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0148 DescriptionList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0148" } });
  await measure(app, "0148 DescriptionList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0148 DESCRIPTIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
