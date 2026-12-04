import AppKit
import Foundation

/// Fires `onTick` periodically and after the Mac wakes up. The owner decides
/// whether a backup is due, so sleep or a closed app never skips one: the next
/// tick after the interval passes takes it.
@MainActor
final class BackupScheduler {
    var onTick: (() -> Void)?

    private var timer: Timer?
    private var wakeObserver: NSObjectProtocol?
    private let checkInterval: TimeInterval

    init(checkInterval: TimeInterval = 600) {
        self.checkInterval = checkInterval
    }

    func start() {
        stop()

        let timer = Timer(timeInterval: checkInterval, repeats: true) { [weak self] _ in
            Task { @MainActor in self?.onTick?() }
        }
        timer.tolerance = 60
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer

        wakeObserver = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didWakeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in self?.onTick?() }
        }

        onTick?()
    }

    func stop() {
        timer?.invalidate()
        timer = nil
        if let wakeObserver {
            NSWorkspace.shared.notificationCenter.removeObserver(wakeObserver)
        }
        wakeObserver = nil
    }
}
