import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0644 OrderPlacedConfirmation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0644" } });
  await measure(app, "0644 OrderPlacedConfirmation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0644 ORDERPLACEDCONFIRMATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
