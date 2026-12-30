// `./rig`: the rig vocabulary and checks (from @charamove/player), the types rig tools take and give, and
// stand-ins for the tools, which this package does not have: they fail with `rigToolsAbsent`.
// scripts/boundaries.mjs keeps this file to the mechanism.

export { diagnoseRig, prepareRigPsdImport } from '../defaultDirection/absentRigTools'
export type { RigMotionPort } from '../motion/motionPort'
export type { ArmVariantSource, DetectedSkeleton, PreparedRigPsdImport, RigPsdImportOptions } from '../rigShapes'
export type { SpeechArticulation, SpeechViseme } from '../speech/articulation'
export { attachTurnKeyforms } from '../turnKeyformsBeside'
export { sameLiveFaceRuntime } from '@charamove/player'
export type { MeropeRigManifest } from '@charamove/player/contract'
export type { AuthoredExpressionKind } from '@charamove/player/contract'
export { AUTHORED_EXPRESSION_KINDS } from '@charamove/player/contract'
export { isLiveMeropeManifest, isRigManifest } from '@charamove/player/contract'
export { isDocumentTurnKeyforms } from '@charamove/player/contract'
export type { MeropeRigImportSource } from '@charamove/player/contract'
export type { ArmVariantGesture } from '@charamove/player/internals'
export { ARM_VARIANT_GESTURES } from '@charamove/player/internals'
