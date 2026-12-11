import { open, test } from "nsh/test";
import { measure } from "./measure";

// The themes a phone shows without scrolling the row: the iOS test agent does not bring a later one into view.
const THEMES = ["AMBER", "VOLT", "PHOSPHOR", "ORTHOGRAPHIC", "AMBER", "VOLT", "PHOSPHOR", "ORTHOGRAPHIC"];

test("0001 Button: presses and theme switches", async () => {
  const app = await open("../App.tsx", { storage: { page: "0001" } });
  await measure(app, "0001 Button press and theme", async () => {
    for (const theme of THEMES) {
      await app.press("CREATE NEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
