from core import VoxelModel


class Symbol:
    id = ""
    tags = ()
    seed = 1

    def create(self):
        model = VoxelModel(self.seed)
        self.build(model)
        return model

    def build(self, model):
        raise NotImplementedError


class SymbolRegistry:
    def __init__(self):
        self.items = []

    def register(self, cls):
        self.items.append(cls())
        return cls

    def all(self):
        return list(self.items)


registry = SymbolRegistry()
