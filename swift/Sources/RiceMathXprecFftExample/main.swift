import RiceMathXprecFft

let a: [Double] = [1, 0, 2, 0]
let b: [Double] = [3, 0, 4, 0]
do {
    let c = try XprecFft.convolve(a, b)
    print("convolve: \(c[0]) \(c[2]) \(c[4])")
    _ = try XprecFft.unit(k: 1, n: 0)
} catch let error as XprecFftError {
    print("error: \(error.kind) \(error.argument)")
} catch {
    print("unexpected: \(error)")
}
