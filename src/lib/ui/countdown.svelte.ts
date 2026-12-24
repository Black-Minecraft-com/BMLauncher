export function countdown() {
	let left = $state<number | null>(null);
	let timer: ReturnType<typeof setInterval> | undefined;

	function stop() {
		clearInterval(timer);
		timer = undefined;
	}

	function start(seconds: number) {
		stop();
		left = seconds;
		if (seconds <= 0) return;
		timer = setInterval(() => {
			left = (left ?? 0) - 1;
			if (left <= 0) stop();
		}, 1000);
	}

	return {
		get left() {
			return left;
		},
		start,
		stop
	};
}
