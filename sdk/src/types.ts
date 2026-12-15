/**
 * Type definitions for hybrid quantum-proof layer.
 */

export enum AlgorithmId {
  Ed25519 = 1,
  MlDsa65 = 2,
  MlDsa87 = 3,
  SlhDsa = 4,
}

export interface HybridKeypairInfo {
  classicalPublicKey: Uint8Array;
  pqPublicKey: Uint8Array;
  binding: Uint8Array;
  classicalAlg: AlgorithmId;
  pqAlg: AlgorithmId;
}

export interface HybridSignatureInfo {
  classicalSignature: Uint8Array;
  pqSignature: Uint8Array;
  binding: Uint8Array;
  classicalAlg: AlgorithmId;
  pqAlg: AlgorithmId;
}

export interface VerificationResult {
  valid: boolean;
  bindingMatch: boolean;
  classicalValid: boolean;
  pqValid: boolean;
  error?: string;
}

export interface RotationStatement {
  oldBinding: Uint8Array;
  newBinding: Uint8Array;
  timestamp: number;
  nonce: Uint8Array;
  signature: HybridSignatureInfo;
}
