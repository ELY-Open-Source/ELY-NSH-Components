import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0877 ReferenceRangeBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0877" } });
  await measure(app, "0877 ReferenceRangeBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0877 REFERENCERANGEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
