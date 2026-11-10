import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { BrowserRouter } from "react-router"
import { LazyMotion, MotionConfig, domAnimation } from "motion/react"
import App from "@/App"
import "@/index.css"

// Scroll-reveal styles only hide content once JavaScript is running.
document.documentElement.classList.add("js")

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {/* LazyMotion + m.* keeps only the DOM animation features in the entry bundle. */}
    <LazyMotion features={domAnimation} strict>
      <MotionConfig reducedMotion="user">
        <BrowserRouter>
          <App />
        </BrowserRouter>
      </MotionConfig>
    </LazyMotion>
  </StrictMode>,
)
