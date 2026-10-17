import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"
import { cn } from "@/lib/utils"

// The project's single Button primitive (shadcn shape, native <button>).
// Links that should look like buttons use `buttonVariants` on an <a>/<Link>
// instead of nesting a button inside an anchor.
export const buttonVariants = cva(
  "inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full border font-medium transition-[background-color,color,border-color,transform] duration-200 outline-none select-none focus-visible:outline-2 focus-visible:outline-offset-3 focus-visible:outline-cobalt active:translate-y-px disabled:cursor-not-allowed disabled:opacity-55 aria-disabled:cursor-not-allowed aria-disabled:opacity-55 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
  {
    variants: {
      variant: {
        default: "border-transparent bg-cobalt text-primary-foreground hover:bg-cobalt-deep",
        ink: "border-transparent bg-ink text-paper hover:bg-cobalt-deep",
        outline: "border-ink/25 bg-transparent text-ink hover:border-ink hover:bg-sheet",
        ghost: "border-transparent text-ink hover:bg-paper-deep",
        gate: "border-transparent bg-gate text-ink hover:bg-[#b07806]",
        link: "border-transparent rounded-none px-0 text-cobalt underline-offset-4 hover:underline",
      },
      size: {
        default: "h-10 px-5 text-[0.95rem]",
        sm: "h-8 px-3.5 text-sm",
        lg: "h-12 px-6 text-base",
        icon: "size-9",
      },
    },
    defaultVariants: { variant: "default", size: "default" },
  },
)

export interface ButtonProps extends React.ComponentProps<"button">, VariantProps<typeof buttonVariants> {}

export function Button({ className, variant, size, type = "button", ...props }: ButtonProps) {
  return <button type={type} data-slot="button" className={cn(buttonVariants({ variant, size, className }))} {...props} />
}
