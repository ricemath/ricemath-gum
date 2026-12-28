import RiceMathGum

do {
    let u = try Gum.combinedStandardUncertainty(c: [3.0, 2.0], u: [0.1, 0.2])
    print("combined standard uncertainty: \(u)")
    let k = try Gum.coverageFactor(p: 0.95, nu: 10.0)
    print("coverage factor: \(k)")
} catch let error as GumError {
    print("error: \(error.kind) \(error.field)")
}
